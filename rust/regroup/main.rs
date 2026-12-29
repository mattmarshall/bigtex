//! Regroups a translated program by topic.
//!
//! ```text
//! regroup PLAN CRATE OUT PRELUDE PROGRAM [HAND-WRITTEN...] MAIN
//! ```
//!
//! OUT is the directory of the crate or, when it ends in `.rs`, one file with all of it.
//!
//! The translation has the shape of the original: one structure with every global variable,
//! a method for every routine, and a module for each part of the book. PLAN says where each
//! part goes in a tree of modules, and which variables belong together. The rest follows:
//!
//! - The variables of a `state` line become a structure, which is one field of the program's.
//! - A routine that reaches the variables of one structure only, itself and through all that
//!   it calls, becomes a method of that structure. One that reaches none becomes a function.
//! - Every other routine stays a method of the program's structure, in the module of its part.
//!
//! Nothing is left out or said twice: an item without a place, or a name in the plan that the
//! program does not have, is an error. At the end `check` reads the result back, undoes the
//! three steps, and compares it with what it started from.

use proc_macro2::Span;
use quote::ToTokens;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::Path;
use syn::visit::Visit;
use syn::visit_mut::VisitMut;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Set = BTreeSet<String>;

// ---------------------------------------------------------------------------------- the plan

#[derive(Default, Clone)]
struct Module {
    path: String,
    title: String,
    parts: Vec<String>,
    files: Vec<String>,
    states: Vec<State>,
    /// Modules of which this one, and those below it, use everything.
    uses: Vec<String>,
}

#[derive(Clone)]
struct State {
    field: String,
    name: String,
    vars: Vec<String>,
}

struct Plan {
    /// What the crate is, for its documentation.
    about: String,
    /// The type of the program's structure.
    program: String,
    modules: Vec<Module>,
    /// Variables that stay in the program's structure.
    own: Vec<String>,
    /// Names that not every version of the program has.
    maybe: Set,
    /// The module of each item that a `take` line names.
    taken: BTreeMap<String, usize>,
}

fn read_plan(text: &str) -> Result<Plan> {
    let mut plan = Plan {
        about: String::new(),
        program: String::new(),
        modules: vec![],
        own: vec![],
        maybe: Set::new(),
        taken: BTreeMap::new(),
    };
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (word, rest) = line
            .split_once(' ')
            .ok_or(format!("line {}: {line}", n + 1))?;
        let words: Vec<String> = rest.split_whitespace().map(str::to_string).collect();
        if word == "program" {
            plan.program = rest.to_string();
            continue;
        }
        if word == "about" {
            plan.about = rest.to_string();
            continue;
        }
        if word == "maybe" {
            plan.maybe.extend(words);
            continue;
        }
        if word == "own" {
            plan.own.extend(words);
            continue;
        }
        if word == "mod" {
            let (path, title) = rest
                .split_once(" | ")
                .ok_or(format!("line {}: a module needs a title", n + 1))?;
            plan.modules.push(Module {
                path: path.trim().into(),
                title: title.trim().into(),
                ..Module::default()
            });
            continue;
        }
        let at = plan
            .modules
            .len()
            .checked_sub(1)
            .ok_or("the plan starts with a module")?;
        match word {
            "parts" => {
                for w in words {
                    plan.modules[at].parts.push(w);
                }
            }
            "take" => {
                for w in words {
                    if plan.taken.insert(w.clone(), at).is_some() {
                        return Err(format!("{w} is taken twice").into());
                    }
                }
            }
            "uses" => plan.modules[at].uses.extend(words),
            // A module for each file, below the last `mod`.
            "each" => {
                let parent = plan
                    .modules
                    .iter()
                    .rposition(|m| !m.title.is_empty())
                    .ok_or("each file of what?")?;
                let parent = plan.modules[parent].path.clone();
                for file in words {
                    let stem = file.trim_end_matches(".rs");
                    plan.modules.push(Module {
                        path: format!("{parent}::{}", stem.to_lowercase()),
                        files: vec![file.clone()],
                        ..Module::default()
                    });
                }
            }
            "file" => plan.modules[at].files.extend(words),
            "state" if words.len() > 2 => plan.modules[at].states.push(State {
                field: words[0].clone(),
                name: words[1].clone(),
                vars: words[2..].to_vec(),
            }),
            _ => return Err(format!("line {}: {line}", n + 1).into()),
        }
    }
    for m in &mut plan.modules {
        if m.title.is_empty() {
            m.title = format!("From `{}`", m.files[0].trim_end_matches(".rs"));
        }
    }
    Ok(plan)
}

// ------------------------------------------------------------------------------- the program

/// A part of the book: its number, its title, and its commentary by sections. The text before
/// the first section is not there.
struct Part {
    title: String,
    first: usize,
    last: usize,
    text: String,
}

/// The number of a part, and the letters after it: change files add parts such as 32a.
type Label = (usize, String);

fn label(text: &str) -> Label {
    let at = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    (text[..at].parse().unwrap_or(0), text[at..].to_string())
}

fn shown(l: &Label) -> String {
    format!("{}{}", l.0, l.1)
}

struct Method {
    f: syn::ImplItemFn,
    module: usize,
    /// `None` when the program's own structure has it.
    home: Home,
}

#[derive(Clone, PartialEq, Debug)]
enum Home {
    Program,
    State(String),
    Function,
}

fn doc_of(attrs: &[syn::Attribute]) -> String {
    let mut out = vec![];
    for a in attrs {
        if let syn::Meta::NameValue(nv) = &a.meta {
            if let (
                true,
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(s),
                    ..
                }),
            ) = (nv.path.is_ident("doc"), &nv.value)
            {
                out.extend(
                    s.value()
                        .lines()
                        .map(|l| l.strip_prefix(' ').unwrap_or(l).trim_end().to_string()),
                );
                if s.value().is_empty() {
                    out.push(String::new());
                }
            }
        }
    }
    out.join("\n")
}

fn set_doc(attrs: &mut Vec<syn::Attribute>, text: &str, inner: bool) {
    attrs.retain(|a| !a.path().is_ident("doc"));
    let docs = text.lines().map(|l| {
        let l = if l.is_empty() {
            String::new()
        } else {
            format!(" {l}")
        };
        if inner {
            syn::parse_quote!(#![doc = #l])
        } else {
            syn::parse_quote!(#[doc = #l])
        }
    });
    let docs: Vec<syn::Attribute> = docs.collect();
    attrs.splice(0..0, docs);
}

/// The section `§123` that the documentation of an item ends with.
fn section(doc: &str) -> Option<usize> {
    doc.lines().last()?.strip_prefix('§')?.parse().ok()
}

fn is_self(e: &syn::Expr) -> bool {
    matches!(e, syn::Expr::Path(p) if p.path.is_ident("self"))
}

fn self_type(i: &syn::ItemImpl) -> String {
    match &*i.self_ty {
        syn::Type::Path(p) => p
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default(),
        _ => String::new(),
    }
}

/// The variables that a body names, and the methods that it calls, on `self`.
#[derive(Default)]
struct Uses {
    vars: Set,
    calls: Set,
    whole: bool,
}

impl<'a> Visit<'a> for Uses {
    fn visit_expr_field(&mut self, e: &'a syn::ExprField) {
        match &e.member {
            syn::Member::Named(n) if is_self(&e.base) => {
                self.vars.insert(n.to_string());
            }
            _ => syn::visit::visit_expr_field(self, e),
        }
    }
    fn visit_expr_method_call(&mut self, e: &'a syn::ExprMethodCall) {
        if is_self(&e.receiver) {
            self.calls.insert(e.method.to_string());
            e.args.iter().for_each(|a| self.visit_expr(a));
        } else {
            syn::visit::visit_expr_method_call(self, e);
        }
    }
    fn visit_expr_path(&mut self, e: &'a syn::ExprPath) {
        // `self` for itself, as in `f(self)`.
        self.whole |= e.path.is_ident("self");
    }
}

// ------------------------------------------------------------------------- where things live

struct Places {
    program: String,
    /// The field of the program's structure that has a variable.
    var_state: HashMap<String, String>,
    homes: HashMap<String, Home>,
}

impl Places {
    /// Rewrites `self.x` and `self.f(…)` of a method that lives in `home`.
    fn rewrite(&self, home: &Home) -> Rewrite<'_> {
        let own = match home {
            Home::State(s) => Some(s.clone()),
            _ => None,
        };
        Rewrite { places: self, own }
    }
}

struct Rewrite<'a> {
    places: &'a Places,
    own: Option<String>,
}

impl Rewrite<'_> {
    fn through(&self, state: &str) -> syn::Expr {
        if self.own.as_deref() == Some(state) {
            return syn::parse_quote!(self);
        }
        let f = syn::Ident::new(state, Span::call_site());
        syn::parse_quote!(self.#f)
    }
}

impl VisitMut for Rewrite<'_> {
    fn visit_expr_mut(&mut self, e: &mut syn::Expr) {
        match e {
            syn::Expr::Field(f) if is_self(&f.base) => {
                if let syn::Member::Named(n) = &f.member {
                    if let Some(s) = self.places.var_state.get(&n.to_string()) {
                        f.base = Box::new(self.through(s));
                    }
                }
                return;
            }
            syn::Expr::MethodCall(m) if is_self(&m.receiver) => {
                m.args.iter_mut().for_each(|a| self.visit_expr_mut(a));
                match self.places.homes.get(&m.method.to_string()) {
                    Some(Home::State(s)) => m.receiver = Box::new(self.through(s)),
                    Some(Home::Function) => {
                        let (f, args) = (&m.method, &m.args);
                        *e = syn::parse_quote!(#f(#args));
                    }
                    _ => {}
                }
                return;
            }
            _ => {}
        }
        syn::visit_mut::visit_expr_mut(self, e);
    }
}

/// The names of items that a piece of syntax may use: the first word of each path.
#[derive(Default)]
struct Names(Set, bool);

impl<'a> Visit<'a> for Names {
    fn visit_expr_path(&mut self, e: &'a syn::ExprPath) {
        // A variable, unless it is a constant or a longer path. Only files by hand (`.1`)
        // use a function as a value.
        let variable = e
            .path
            .get_ident()
            .is_some_and(|i| !i.to_string().starts_with(char::is_uppercase));
        if !variable || self.1 {
            syn::visit::visit_expr_path(self, e);
        }
    }
    fn visit_expr_call(&mut self, e: &'a syn::ExprCall) {
        if let syn::Expr::Path(p) = &*e.func {
            self.visit_path(&p.path);
        }
        syn::visit::visit_expr_call(self, e);
    }
    fn visit_path(&mut self, p: &'a syn::Path) {
        if p.leading_colon.is_none() {
            self.0.insert(p.segments[0].ident.to_string());
        }
        syn::visit::visit_path(self, p);
    }
    fn visit_pat_ident(&mut self, p: &'a syn::PatIdent) {
        // In a pattern a constant looks like a new variable.
        let name = p.ident.to_string();
        if name.starts_with(char::is_uppercase) {
            self.0.insert(name);
        }
        syn::visit::visit_pat_ident(self, p);
    }
}

// ---------------------------------------------------------------------------------- the work

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [plan, krate, out, prelude, program, hand @ .., main] = args.as_slice() else {
        return Err("usage: regroup PLAN CRATE OUT PRELUDE PROGRAM [HAND-WRITTEN...] MAIN".into());
    };
    let read = |path: &String| std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"));
    let plan = read_plan(&read(plan)?)?;
    let prelude = read(prelude)?;
    let input = syn::parse_file(&(prelude.clone() + &read(program)?))?;
    let mut hands: Vec<(String, String)> = vec![];
    for path in hand {
        let name = Path::new(path)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        hands.extend(divide(&name, &read(path)?));
    }
    let (files, order) = regroup(&plan, krate, &prelude, &input, &hands, &read(main)?)?;
    let same = check(&plan, &input, &files)?;
    println!(
        "{krate}: {} modules; {same} items, all as they were",
        order.len()
    );
    if out.ends_with(".rs") {
        return Ok(std::fs::write(out, joined(krate, &files, &order)?)?);
    }
    for (path, text) in &files {
        let path = Path::new(out).join(path);
        std::fs::create_dir_all(path.parent().ok_or("a file needs a directory")?)?;
        std::fs::write(path, text)?;
    }
    Ok(())
}

/// The files in a piece. The C of a program is one piece, with a line `// File: NAME` where
/// each file of the C starts.
fn divide(name: &str, text: &str) -> Vec<(String, String)> {
    let files: Vec<_> = text
        .split("\n// File: ")
        .skip(1)
        .filter_map(|f| f.split_once('\n'))
        .collect();
    if files.is_empty() {
        return vec![(name.into(), text.into())];
    }
    files
        .iter()
        .map(|(name, body)| (name.trim().into(), body.trim().to_string() + "\n"))
        .collect()
}

/// The crate as one file, for a compiler that wants to know all files before they are written.
fn joined(krate: &str, files: &BTreeMap<String, String>, order: &[String]) -> Result<String> {
    let inline = |path: &str| -> Option<&String> { files.get(&format!("src/{path}.rs")) };
    fn fill(
        text: &str,
        path: &str,
        order: &[String],
        inline: &dyn Fn(&str) -> Option<String>,
    ) -> String {
        let mut out = String::new();
        for line in text.lines() {
            let name = line
                .strip_prefix("pub mod ")
                .and_then(|l| l.strip_suffix(';'));
            let child = name.map(|n| {
                if path.is_empty() {
                    n.to_string()
                } else {
                    format!("{path}::{n}")
                }
            });
            match child
                .filter(|c| order.contains(c))
                .and_then(|c| Some((inline(&c.replace("::", "/"))?, c)))
            {
                Some((body, c)) => {
                    out += &format!(
                        "pub mod {} {{\n{}}}\n",
                        name.unwrap_or_default(),
                        fill(&body, &c, order, inline)
                    );
                }
                None => out += &format!("{line}\n"),
            }
        }
        out
    }
    let lib = files.get("src/lib.rs").ok_or("no lib.rs")?;
    let main = files.get("src/main.rs").ok_or("no main.rs")?;
    let main = main.replacen("\nfn main()", "\npub fn main()", 1);
    let text = fill(lib, "", order, &|path| inline(path).cloned());
    Ok(format!("{text}\nextern crate self as {krate};\n\nmod start {{\n{main}}}\n\nfn main() {{\n    start::main()\n}}\n"))
}

/// Something that the documentation can link to.
struct Target {
    path: String,
    field: bool,
}

struct Out {
    /// Documentation that Knuth wrote, by parts.
    parts: Vec<(Label, String)>,
    items: Vec<syn::Item>,
    program: Vec<syn::ImplItemFn>,
    states: BTreeMap<String, Vec<syn::ImplItemFn>>,
}

fn file_of(modules: &[Module], at: usize) -> String {
    let path = modules[at].path.replace("::", "/");
    format!("src/{path}.rs")
}

/// The files of the crate, and the paths of its modules.
type Crate = (BTreeMap<String, String>, Vec<String>);

fn regroup(
    plan: &Plan,
    krate: &str,
    prelude: &str,
    input: &syn::File,
    hands: &[(String, String)],
    main: &str,
) -> Result<Crate> {
    let modules = &plan.modules;
    // The parts of the book, from the documentation of the modules.
    let mut parts: BTreeMap<Label, Part> = BTreeMap::new();
    let mut part_items: BTreeMap<Label, Vec<syn::Item>> = BTreeMap::new();
    let mut outside: Vec<syn::Item> = vec![];
    for item in &input.items {
        let syn::Item::Mod(m) = item else {
            outside.push(item.clone());
            continue;
        };
        let doc = doc_of(&m.attrs);
        let (head, text) = doc.split_once("\n\n").unwrap_or((&doc, ""));
        let (number, title) = head
            .strip_prefix("Part ")
            .and_then(|h| h.split_once(": "))
            .ok_or(format!("{} is not a part", m.ident))?;
        let items = m.content.as_ref().map(|c| c.1.clone()).unwrap_or_default();
        part_items.insert(label(number), items);
        parts.insert(
            label(number),
            Part {
                title: title.into(),
                first: 0,
                last: 0,
                text: text.into(),
            },
        );
    }
    let mut part_module: BTreeMap<Label, usize> = BTreeMap::new();
    for (at, m) in modules.iter().enumerate() {
        for p in &m.parts {
            if part_module.insert(label(p), at).is_some() {
                return Err(format!("part {p} goes to two modules").into());
            }
        }
    }
    if let Some(p) = parts.keys().find(|p| !part_module.contains_key(p)) {
        return Err(format!("part {} has no module", shown(p)).into());
    }

    // The items, the methods and the variables, each with its module.
    let mut outs: Vec<Out> = modules
        .iter()
        .map(|_| Out {
            parts: vec![],
            items: vec![],
            program: vec![],
            states: BTreeMap::new(),
        })
        .collect();
    let mut methods: BTreeMap<String, Method> = BTreeMap::new();
    let mut order: Vec<String> = vec![];
    let mut root: Vec<syn::ImplItemFn> = vec![];
    let mut vars: Vec<syn::Field> = vec![];
    let mut taken: Set = Set::new();
    let mut starts: BTreeMap<Label, usize> = BTreeMap::new();
    let place = |name: &str, part: Option<&Label>, taken: &mut Set| -> Result<usize> {
        if let Some(at) = plan.taken.get(name) {
            taken.insert(name.into());
            return Ok(*at);
        }
        part.and_then(|p| part_module.get(p).copied())
            .ok_or(format!("{name} has no module").into())
    };
    let all = part_items
        .into_iter()
        .flat_map(|(p, items)| items.into_iter().map(move |i| (Some(p.clone()), i)));
    for (part, item) in outside.into_iter().map(|i| (None, i)).chain(all) {
        match item {
            syn::Item::Use(_) => {}
            syn::Item::Struct(s) if s.ident == plan.program => vars.extend(s.fields),
            syn::Item::Impl(i) if self_type(&i) == plan.program && i.trait_.is_none() => {
                for f in i.items {
                    let syn::ImplItem::Fn(f) = f else {
                        return Err("only routines are expected in the program".into());
                    };
                    let name = f.sig.ident.to_string();
                    if f.sig.receiver().is_none() {
                        root.push(f);
                        continue;
                    }
                    let module = place(&name, part.as_ref(), &mut taken)?;
                    if let (Some(p), Some(s)) = (part.clone(), section(&doc_of(&f.attrs))) {
                        let e = starts.entry(p).or_insert(s);
                        *e = s.min(*e);
                    }
                    order.push(name.clone());
                    methods.insert(
                        name,
                        Method {
                            f,
                            module,
                            home: Home::Program,
                        },
                    );
                }
            }
            syn::Item::Impl(i) => {
                let at = place(&self_type(&i), part.as_ref(), &mut taken)?;
                outs[at].items.push(syn::Item::Impl(i));
            }
            item => {
                let name = name_of(&item).ok_or("an item without a name")?;
                let at = place(&name, part.as_ref(), &mut taken)?;
                outs[at].items.push(item);
            }
        }
    }
    if let Some(n) = plan
        .taken
        .keys()
        .find(|n| !taken.contains(*n) && !plan.maybe.contains(*n))
    {
        return Err(format!("the program has no {n}").into());
    }
    // Which sections a part has: its headings and its items say where it starts.
    for (p, part) in &mut parts {
        let head = part
            .text
            .lines()
            .find_map(|l| l.strip_prefix("# §")?.parse().ok());
        part.first = head
            .into_iter()
            .chain(starts.get(p).copied())
            .min()
            .unwrap_or(0);
    }
    let firsts: Vec<(Label, usize)> = parts.iter().map(|(p, x)| (p.clone(), x.first)).collect();
    for w in firsts.windows(2) {
        if let Some(p) = parts.get_mut(&w[0].0) {
            p.last = w[1].1.saturating_sub(1);
        }
    }

    // The variables.
    let known: Set = vars
        .iter()
        .filter_map(|v| v.ident.as_ref())
        .map(|v| v.to_string())
        .collect();
    // `*` in a state: also the variables that its parts introduce, unless another names them.
    let named: Set = modules
        .iter()
        .flat_map(|m| &m.states)
        .flat_map(|s| s.vars.iter().cloned())
        .chain(plan.own.iter().cloned())
        .collect();
    let mut introduced: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    for v in &vars {
        let name = v.ident.as_ref().map(|i| i.to_string()).unwrap_or_default();
        let part = section(&doc_of(&v.attrs)).and_then(|s| {
            parts
                .iter()
                .filter(|p| p.1.first <= s && p.1.first > 0)
                .max_by_key(|p| p.1.first)
        });
        if let (Some((p, _)), false) = (part, named.contains(&name)) {
            introduced.entry(part_module[p]).or_default().push(name);
        }
    }
    let mut modules = modules.clone();
    for (at, m) in modules.iter_mut().enumerate() {
        for s in &mut m.states {
            if s.vars.iter().any(|v| v == "*") {
                s.vars.retain(|v| v != "*");
                s.vars.extend(introduced.remove(&at).unwrap_or_default());
            }
            s.vars
                .retain(|v| known.contains(v) || !plan.maybe.contains(v));
        }
    }
    let modules = &modules;
    let mut places = Places {
        program: plan.program.clone(),
        var_state: HashMap::new(),
        homes: HashMap::new(),
    };
    for m in modules {
        for s in &m.states {
            for v in &s.vars {
                if places
                    .var_state
                    .insert(v.clone(), s.field.clone())
                    .is_some()
                {
                    return Err(format!("the variable {v} is in two structures").into());
                }
            }
        }
    }
    let missing: Vec<_> = known
        .iter()
        .filter(|v| !places.var_state.contains_key(*v) && !plan.own.contains(v))
        .cloned()
        .collect();
    let extra: Vec<_> = places
        .var_state
        .keys()
        .filter(|v| !known.contains(*v))
        .cloned()
        .collect();
    if !missing.is_empty() || !extra.is_empty() {
        return Err(format!(
            "variables without a structure: {missing:?}; not in the program: {extra:?}"
        )
        .into());
    }

    // What each routine reaches, directly and through its calls.
    let mut reach: BTreeMap<String, (Set, bool, Set)> = BTreeMap::new();
    for (name, m) in &methods {
        let mut u = Uses::default();
        u.visit_block(&m.f.block);
        let states = u
            .vars
            .iter()
            .filter_map(|v| places.var_state.get(v).cloned())
            .collect();
        u.whole |= u.vars.iter().any(|v| plan.own.contains(v));
        let unknown = u.calls.iter().any(|c| !methods.contains_key(c));
        reach.insert(name.clone(), (states, u.whole || unknown, u.calls));
    }
    loop {
        let mut changed = false;
        for name in &order {
            let (mut states, mut whole, calls) = reach[name].clone();
            for c in &calls {
                if let Some((s, w, _)) = reach.get(c) {
                    states.extend(s.iter().cloned());
                    whole |= w;
                }
            }
            changed |= states.len() != reach[name].0.len() || whole != reach[name].1;
            reach.insert(name.clone(), (states, whole, calls));
        }
        if !changed {
            break;
        }
    }
    for (name, m) in &mut methods {
        let (states, whole, _) = &reach[name];
        // `main_program` is the start of everything, and the runtime library calls it.
        m.home = match (*whole || name == "main_program", states.len()) {
            (false, 0) => Home::Function,
            (false, 1) => Home::State(states.iter().next().cloned().unwrap_or_default()),
            _ => Home::Program,
        };
        places.homes.insert(name.clone(), m.home.clone());
    }

    // The structures.
    let new = root
        .iter()
        .find(|f| f.sig.ident == "new")
        .ok_or("the program has no `new`")?;
    let mut inits: HashMap<String, syn::FieldValue> = HashMap::new();
    let Some(syn::Stmt::Expr(syn::Expr::Struct(s), _)) = new.block.stmts.last() else {
        return Err("`new` is not a structure".into());
    };
    for f in &s.fields {
        if let syn::Member::Named(n) = &f.member {
            inits.insert(n.to_string(), f.clone());
        }
    }
    let field_of: HashMap<String, syn::Field> = vars
        .iter()
        .map(|v| {
            (
                v.ident.as_ref().map(|i| i.to_string()).unwrap_or_default(),
                v.clone(),
            )
        })
        .collect();
    let mut program_fields: Vec<syn::Field> = vec![];
    let mut program_inits: Vec<syn::FieldValue> = vec![];
    let mut state_module: HashMap<String, (usize, String)> = HashMap::new();
    let type_of = |n: &str| syn::Ident::new(n, Span::call_site());
    for (at, m) in modules.iter().enumerate() {
        for s in &m.states {
            state_module.insert(s.field.clone(), (at, s.name.clone()));
            let (field, name) = (type_of(&s.field), type_of(&s.name));
            let fields: Vec<_> = s.vars.iter().map(|v| field_of[v].clone()).collect();
            let values: Vec<_> = s.vars.iter().map(|v| inits[v].clone()).collect();
            let title = format!(" {}.", m.title);
            outs[at]
                .items
                .push(syn::parse_quote!(#[doc = #title] pub struct #name { #(#fields),* }));
            outs[at].items.push(syn::parse_quote!(impl Default for #name { fn default() -> Self { #name { #(#values),* } } }));
            program_fields.push(syn::parse_quote!(#[doc = #title] pub #field: #name));
            program_inits.push(syn::parse_quote!(#field: #name::default()));
        }
    }

    for v in plan
        .own
        .iter()
        .filter(|v| known.contains(*v) || !plan.maybe.contains(*v))
    {
        program_fields.push(
            field_of
                .get(v)
                .cloned()
                .ok_or(format!("the program has no {v}"))?,
        );
        program_inits.push(inits[v].clone());
    }

    // The methods, rewritten, in the order of the book.
    for name in &order {
        let m = &methods[name];
        let mut f = m.f.clone();
        places.rewrite(&m.home).visit_block_mut(&mut f.block);
        let out = &mut outs[m.module];
        match &m.home {
            Home::Program => out.program.push(f),
            Home::State(s) => out.states.entry(s.clone()).or_default().push(f),
            Home::Function => {
                f.sig.inputs = f.sig.inputs.into_iter().skip(1).collect();
                out.items.push(syn::Item::Fn(syn::ItemFn {
                    attrs: f.attrs,
                    vis: f.vis,
                    sig: f.sig,
                    block: Box::new(f.block),
                }));
            }
        }
    }
    for (p, part) in &parts {
        outs[part_module[p]]
            .parts
            .push((p.clone(), part.text.clone()));
    }

    // The files by hand keep their text; only the paths to variables and items change.
    let mut hand_at: Vec<(usize, &str, &str)> = vec![];
    for (name, text) in hands {
        let at = modules
            .iter()
            .position(|m| m.files.contains(name))
            .ok_or(format!("{name} has no module"))?;
        hand_at.push((at, name, text));
    }

    // Where every item is, for `use` lines and for links in the documentation.
    let program = plan.program.clone();
    let mut item_at: HashMap<String, usize> = HashMap::new();
    let mut targets: HashMap<String, Target> = HashMap::new();
    let full = |at: usize| format!("crate::{}", modules[at].path);
    for (at, out) in outs.iter().enumerate() {
        for item in &out.items {
            if matches!(item, syn::Item::Impl(_)) {
                continue;
            }
            let Some(n) = name_of(item) else { continue };
            item_at.insert(n.clone(), at);
            targets.insert(
                n.to_lowercase(),
                Target {
                    path: format!("{}::{n}", full(at)),
                    field: false,
                },
            );
        }
    }
    if let Some(f) = modules
        .iter()
        .flat_map(|m| &m.files)
        .find(|f| !plan.maybe.contains(*f) && !hands.iter().any(|h| h.0 == **f))
    {
        return Err(format!("there is no {f}").into());
    }
    // A module can have nothing in it, in a version of the program without what `maybe` names.
    let holds = |at: usize| {
        let (m, out) = (&modules[at], &outs[at]);
        !m.parts.is_empty()
            || !out.items.is_empty()
            || !out.states.is_empty()
            || !out.program.is_empty()
            || hand_at.iter().any(|h| h.0 == at)
    };
    let kept: Vec<bool> = modules
        .iter()
        .map(|m| {
            (0..modules.len()).any(|i| {
                holds(i)
                    && (modules[i].path == m.path
                        || modules[i].path.starts_with(&format!("{}::", m.path)))
            })
        })
        .collect();
    let kept: Vec<&Module> = modules
        .iter()
        .zip(kept)
        .filter(|m| m.1)
        .map(|m| m.0)
        .collect();
    // Both can have an item of one name; each means its own.
    let mut by_hand_at: HashMap<String, usize> = HashMap::new();
    for (at, name, text) in &hand_at {
        for item in syn::parse_file(text)
            .map_err(|e| format!("{name}: {e}"))?
            .items
        {
            if !matches!(item, syn::Item::Impl(_) | syn::Item::Use(_)) {
                if let Some(n) = name_of(&item) {
                    by_hand_at.insert(n, *at);
                }
            }
        }
    }
    for (n, at) in &item_at {
        by_hand_at.entry(n.clone()).or_insert(*at);
    }
    for (n, at) in &by_hand_at {
        item_at.entry(n.clone()).or_insert(*at);
    }
    for (name, state) in &places.var_state {
        let (at, ty) = &state_module[state];
        targets.insert(
            name.clone(),
            Target {
                path: format!("{}::{ty}::{name}", full(*at)),
                field: true,
            },
        );
    }
    for (name, m) in &methods {
        // `set_link` is written `link(p):=…` in the book, and `type_` is `type`.
        let path = match &m.home {
            Home::Program => format!("crate::{program}::{name}"),
            Home::State(s) => format!("{}::{}::{name}", full(state_module[s].0), state_module[s].1),
            Home::Function => format!("{}::{name}", full(m.module)),
        };
        targets.insert(
            name.trim_end_matches('_').into(),
            Target { path, field: false },
        );
    }

    // The translated program calls some routines of the files by hand by their names.
    let called: Set = reach
        .values()
        .flat_map(|r| r.2.iter().cloned())
        .filter(|c| !methods.contains_key(c))
        .collect();
    // So do these files with one another's items: those that two of them name.
    let (mut shared, mut seen) = (called, Set::new());
    for (_, text) in hands {
        for w in words(text) {
            if seen.contains(&w) {
                shared.insert(w);
            } else {
                seen.insert(w);
            }
        }
    }
    let in_main = words(main);
    // Those of the trait can be called only where the trait is known.
    let mut external = Set::new();
    for item in &input.items {
        if let syn::Item::Trait(t) = item {
            external.extend(t.items.iter().filter_map(|i| match i {
                syn::TraitItem::Fn(f) => Some(f.sig.ident.to_string()),
                _ => None,
            }));
        }
    }
    // The files by hand were one file, so each could use what another one brought in.
    let mut brought: HashMap<String, String> = HashMap::new();
    for (_, text) in hands {
        for item in syn::parse_file(text)?.items {
            if let syn::Item::Use(u) = item {
                leaves(&u.tree, "", &mut brought);
            }
        }
    }

    // The text of each file.
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let children = |parent: &str| -> Vec<&Module> {
        kept.iter()
            .copied()
            .filter(|m| match m.path.rsplit_once("::") {
                Some((p, _)) => p == parent,
                None => parent.is_empty(),
            })
            .collect()
    };
    for (at, out) in outs.iter().enumerate() {
        let m = &modules[at];
        if !kept.iter().any(|k| k.path == m.path) {
            continue;
        }
        let mut doc = format!("{}.\n", m.title.trim_end_matches('.'));
        for (_, _, text) in hand_at.iter().filter(|h| h.0 == at) {
            let about = header(text).0;
            if !about.is_empty() {
                let _ = write!(doc, "\n{about}");
            }
        }
        let subs = children(&m.path);
        let mut own: Vec<(String, String, String)> = vec![];
        for f in &out.program {
            let n = f.sig.ident.to_string();
            own.push((
                format!("{program}::{n}"),
                format!("crate::{program}::{n}"),
                summary(&f.attrs),
            ));
        }
        if !own.is_empty() {
            let _ = write!(doc, "\nMethods of [`{program}`]:\n\n");
            for (n, path, s) in &own {
                let short = n.rsplit("::").next().unwrap_or(n);
                let _ = writeln!(
                    doc,
                    "- [`{short}`]({path}){}",
                    if s.is_empty() {
                        String::new()
                    } else {
                        format!(": {s}")
                    }
                );
            }
        }
        for (p, text) in &out.parts {
            let part = &parts[p];
            let last = if part.last >= part.first && part.last > 0 {
                format!(" to §{}", part.last)
            } else {
                String::new()
            };
            let _ = write!(
                doc,
                "\n# {}\n\nPart {} of the book, §{}{last}.\n",
                part.title,
                shown(p),
                part.first
            );
            if !text.is_empty() {
                let _ = write!(
                    doc,
                    "\n{}\n",
                    text.lines()
                        .map(|l| if l.starts_with("# ") {
                            format!("#{l}")
                        } else {
                            l.into()
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                );
            }
        }
        let doc = link(&doc, &targets, &Set::new());

        let mut items = out.items.clone();
        for (s, fs) in &out.states {
            let ty = type_of(&state_module[s].1);
            items.push(syn::parse_quote!(impl #ty { #(#fs)* }));
        }
        if !out.program.is_empty() {
            let ty = type_of(&program);
            let title = format!(" # {}\n\n See [`{}`]({}).", m.title, m.path, full(at));
            let fs = &out.program;
            let mut i: syn::ItemImpl = syn::parse_quote!(impl #ty { #(#fs)* });
            set_doc(
                &mut i.attrs,
                &title.replace("\n ", "\n").trim_start(),
                false,
            );
            items.push(syn::Item::Impl(i));
        }
        items.sort_by_key(|i| match i {
            syn::Item::Const(_) => 0,
            syn::Item::Trait(_) => 1,
            syn::Item::Struct(_) => 1,
            syn::Item::Fn(_) => 3,
            syn::Item::Impl(x) if self_type(x) == program => 4,
            _ => 1,
        });
        let mut linker = Linker { targets: &targets };
        items.iter_mut().for_each(|i| linker.visit_item_mut(i));

        let mut names = Names::default();
        items.iter().for_each(|i| names.visit_item(i));
        let hand: Vec<_> = hand_at.iter().filter(|h| h.0 == at).collect();
        let mut hand_text = String::new();
        for (_, name, text) in &hand {
            let edited =
                edit(text, &places, &shared, &in_main).map_err(|e| format!("{name}: {e}"))?;
            check_by_hand(text, &edited, &places)
                .map_err(|e| format!("{name} after the change: {e}"))?;
            names.1 = true;
            syn::parse_file(&edited)?
                .items
                .iter()
                .for_each(|i| names.visit_item(i));
            let mut own = HashMap::new();
            for item in syn::parse_file(text)?.items {
                if let syn::Item::Use(u) = item {
                    leaves(&u.tree, "", &mut own);
                }
            }
            for n in names
                .0
                .iter()
                .filter(|n| !own.contains_key(*n) && !by_hand_at.contains_key(*n))
            {
                if let Some(path) = brought.get(n) {
                    let _ = writeln!(hand_text, "use {path};");
                }
            }
            hand_text += &header(&edited).1;
        }
        let uses_external = {
            let mut u = Uses::default();
            items.iter().for_each(|i| u.visit_item(i));
            u.calls.iter().any(|c| external.contains(c))
        };
        if uses_external && item_at.contains_key("External") {
            names.0.insert("External".into());
        }

        let mut text = String::new();
        for l in doc.trim_end().lines() {
            text += if l.is_empty() {
                "//!\n".into()
            } else {
                format!("//! {l}\n")
            }
            .as_str();
        }
        if !m.uses.is_empty() {
            text += "#![allow(unused_imports)]\n";
        }
        text.push('\n');
        let uses: Vec<usize> = modules
            .iter()
            .filter(|u| m.path == u.path || m.path.starts_with(&format!("{}::", u.path)))
            .flat_map(|u| &u.uses)
            .filter_map(|u| modules.iter().position(|m| m.path == *u))
            .filter(|u| *u != at)
            .collect();
        let item_at = if hand.is_empty() {
            &item_at
        } else {
            &by_hand_at
        };
        let mut from: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
        let mut library = vec![];
        for n in &names.0 {
            match item_at.get(n) {
                Some(x) if *x != at && !uses.contains(x) => from.entry(*x).or_default().push(n),
                Some(_) => {}
                None if RUNTIME.contains(&n.as_str()) => library.push(n.as_str()),
                None => {}
            }
        }
        if names.0.contains(&program) || !out.program.is_empty() || !out.states.is_empty() {
            for s in out.states.keys() {
                let (x, ty) = &state_module[s];
                if *x != at {
                    from.entry(*x).or_default().push(ty)
                }
            }
        }
        if names.0.contains(&program) || !out.program.is_empty() {
            let _ = writeln!(text, "use crate::{program};");
        }
        for (x, ns) in &mut from {
            ns.sort();
            ns.dedup();
            let line = match ns.as_slice() {
                [n] => format!("use {}::{n};", full(*x)),
                ns if ns.len() <= 12 => format!("use {}::{{{}}};", full(*x), ns.join(", ")),
                _ => format!("use {}::*;", full(*x)),
            };
            text += &wrap(&line);
        }
        for x in &uses {
            let _ = writeln!(text, "use {}::*;", full(*x));
        }
        match library.as_slice() {
            [] => {}
            [n] => text += &format!("use pascal_rt::{n};\n"),
            ns => text += &wrap(&format!("use pascal_rt::{{{}}};", ns.join(", "))),
        }
        if !text.ends_with("\n\n") {
            text.push('\n');
        }
        for s in &subs {
            // The macros of a module are known only after it, and only with this line.
            if hands
                .iter()
                .any(|h| s.files.contains(&h.0) && h.1.contains("macro_rules!"))
            {
                text += "#[macro_use]\n";
            }
            let _ = writeln!(
                text,
                "pub mod {};",
                s.path.rsplit("::").next().unwrap_or(&s.path)
            );
        }
        if !subs.is_empty() {
            text.push('\n');
        }
        text += &hand_text;
        text += &spaced(items);
        files.insert(file_of(modules, at), text.trim_end().to_string() + "\n");
    }

    // The root of the library and the program.
    let entry = root
        .iter()
        .find(|f| f.sig.ident == "entry")
        .ok_or("the program has no `entry`")?;
    let ty = type_of(&program);
    let mut text = format!(
        "//! {}\n//!\n//! [`{program}`] is the whole program. These are its modules:\n//!\n",
        plan.about
    );
    for m in &kept {
        let depth = m.path.matches("::").count();
        let _ = writeln!(
            text,
            "//! {2}- [`{0}`](mod@{0}): {1}",
            m.path,
            m.title,
            "  ".repeat(depth)
        );
    }
    text += "//!\n//! The commentary is Knuth's, and §123 is a section of the book.\n\n";
    // The attributes, with what the prelude says about them.
    let attributes = prelude
        .lines()
        .skip_while(|l| !l.is_empty())
        .take_while(|l| !l.starts_with("use "));
    text += attributes.collect::<Vec<_>>().join("\n").trim();
    text.push('\n');
    text.push('\n');
    for m in children("") {
        let _ = writeln!(text, "pub mod {};", m.path);
    }
    text.push('\n');
    for m in modules.iter().filter(|m| !m.states.is_empty()) {
        let ns: Vec<_> = m.states.iter().map(|s| s.name.as_str()).collect();
        let _ = writeln!(
            text,
            "use {}::{};",
            m.path,
            if ns.len() == 1 {
                ns[0].into()
            } else {
                format!("{{{}}}", ns.join(", "))
            }
        );
    }
    let mut names = Names::default();
    program_fields.iter().for_each(|f| names.visit_type(&f.ty));
    program_inits.iter().for_each(|f| names.visit_expr(&f.expr));
    for n in &names.0 {
        let state = modules.iter().flat_map(|m| &m.states).any(|s| s.name == *n);
        if let (Some(at), false) = (item_at.get(n), state) {
            let _ = writeln!(text, "use {}::{n};", modules[*at].path);
        }
    }
    text.push('\n');
    let doc = format!(" The whole program, with all of its variables, in one structure per topic.");
    text += &spaced(vec![
        syn::parse_quote!(#[doc = #doc] pub struct #ty { #(#program_fields),* }),
        syn::parse_quote!(impl Default for #ty { fn default() -> Self { #ty { #(#program_inits),* } } }),
        syn::parse_quote!(impl #ty { #entry }),
    ]);
    files.insert("src/lib.rs".into(), text);

    let edited = edit(main, &places, &Set::new(), &Set::new())?.replace(
        &format!("{program}::new()"),
        &format!("{program}::default()"),
    );
    let mut names = Names::default();
    syn::parse_file(&edited)?
        .items
        .iter()
        .for_each(|i| names.visit_item(i));
    let mut text = format!("use {krate}::{program};\n");
    for n in &names.0 {
        if let Some(at) = item_at.get(n) {
            let _ = writeln!(text, "use {krate}::{}::{n};", modules[*at].path);
        }
    }
    text += "use pascal_rt::*;\n\n";
    files.insert("src/main.rs".into(), text + edited.trim_start());
    Ok((files, kept.iter().map(|m| m.path.clone()).collect()))
}

const RUNTIME: [&str; 40] = [
    "Item",
    "PascalFile",
    "TextFile",
    "stdout",
    "exit_to",
    "run",
    "Zero",
    "zero",
    "boxed",
    "resized",
    "take",
    "set_text",
    "odd",
    "round",
    "get_u8",
    "put_u8",
    "get_u16",
    "put_u16",
    "get_i32",
    "put_i32",
    "get_f64",
    "put_f64",
    "get_f32",
    "put_f32",
    "get_bool",
    "put_bool",
    "get_char",
    "put_char",
    "get_item",
    "put_item",
    "bytes",
    "get_i16",
    "put_i16",
    "get_i8",
    "put_i8",
    "ByteFile",
    "WordFile",
    "get_i64",
    "put_i64",
    "put_u32",
];

fn name_of(item: &syn::Item) -> Option<String> {
    Some(match item {
        syn::Item::Const(x) => x.ident.to_string(),
        syn::Item::Static(x) => x.ident.to_string(),
        syn::Item::Struct(x) => x.ident.to_string(),
        syn::Item::Enum(x) => x.ident.to_string(),
        syn::Item::Trait(x) => x.ident.to_string(),
        syn::Item::Type(x) => x.ident.to_string(),
        syn::Item::Fn(x) => x.sig.ident.to_string(),
        syn::Item::Impl(x) => self_type(x),
        _ => return None,
    })
}

/// The first sentence of the documentation.
fn summary(attrs: &[syn::Attribute]) -> String {
    let doc = doc_of(attrs);
    let text: String = doc
        .lines()
        .take_while(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if text.starts_with('§') {
        return String::new();
    }
    // A sentence ends before a capital letter, and never inside code.
    let mut code = false;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for (n, (at, c)) in chars.iter().enumerate() {
        code ^= *c == '`';
        let ends = matches!(c, '.' | ':' | '!' | '?')
            && !code
            && chars.get(n + 1).is_some_and(|c| c.1 == ' ');
        let next = chars[n + 1..].iter().map(|c| c.1).find(|c| *c != ' ');
        if ends && next.is_some_and(|c| c.is_uppercase() || c == '`') {
            return text[..*at].to_string() + ".";
        }
    }
    text
}

/// Items with an empty line between them, except between constants.
fn spaced(items: Vec<syn::Item>) -> String {
    let mut text = String::new();
    let mut last_const = false;
    for i in items {
        let is_const = matches!(&i, syn::Item::Const(c) if c.attrs.is_empty());
        if !text.is_empty() && !(is_const && last_const) {
            text.push('\n');
        }
        last_const = is_const;
        let methods = matches!(i, syn::Item::Impl(_) | syn::Item::Trait(_));
        let t = prettyplease::unparse(&syn::File {
            shebang: None,
            attrs: vec![],
            items: vec![i],
        });
        if !methods {
            text += &t;
            continue;
        }
        // An empty line after each method.
        let lines: Vec<&str> = t.lines().collect();
        for (n, l) in lines.iter().enumerate() {
            text += l;
            text.push('\n');
            if *l == "    }" && lines.get(n + 1).is_some_and(|l| *l != "}") {
                text.push('\n');
            }
        }
    }
    text
}

fn wrap(line: &str) -> String {
    if line.len() <= 100 {
        return format!("{line}\n");
    }
    let (head, rest) = line.split_once('{').unwrap_or((line, ""));
    let mut out = format!("{head}{{\n");
    let mut row = String::from("   ");
    for n in rest.trim_end_matches("};").split(", ") {
        if row.len() + n.len() + 2 > 100 {
            out += &row;
            out.push('\n');
            row = String::from("   ");
        }
        let _ = write!(row, " {n},");
    }
    out + &row + "\n};\n"
}

// ------------------------------------------------------------------- links in documentation

struct Linker<'a> {
    targets: &'a HashMap<String, Target>,
}

impl VisitMut for Linker<'_> {
    fn visit_item_const_mut(&mut self, i: &mut syn::ItemConst) {
        self.attrs(
            &mut i.attrs,
            &Set::from([i.ident.to_string().to_lowercase()]),
        );
    }
    fn visit_item_fn_mut(&mut self, i: &mut syn::ItemFn) {
        let own = params(&i.sig);
        self.attrs(&mut i.attrs, &own);
    }
    fn visit_impl_item_fn_mut(&mut self, i: &mut syn::ImplItemFn) {
        let own = params(&i.sig);
        self.attrs(&mut i.attrs, &own);
    }
    fn visit_field_mut(&mut self, i: &mut syn::Field) {
        let own = i.ident.iter().map(|n| n.to_string()).collect();
        self.attrs(&mut i.attrs, &own);
    }
}

impl Linker<'_> {
    fn attrs(&self, attrs: &mut Vec<syn::Attribute>, own: &Set) {
        let doc = doc_of(attrs);
        if !doc.is_empty() {
            set_doc(attrs, &link(&doc, self.targets, own), false);
        }
    }
}

/// The names that mean something else in a routine: its own and those of its parameters.
fn params(sig: &syn::Signature) -> Set {
    let mut out = Set::from([sig.ident.to_string()]);
    for a in &sig.inputs {
        if let syn::FnArg::Typed(t) = a {
            if let syn::Pat::Ident(p) = &*t.pat {
                out.insert(p.ident.to_string());
            }
        }
    }
    out
}

/// Turns `` `get_node` `` into a link where the program has a `get_node`. The addresses
/// stand at the end, so that the text can still be read in the source.
fn link(doc: &str, targets: &HashMap<String, Target>, own: &Set) -> String {
    let mut used: BTreeMap<String, String> = BTreeMap::new();
    let mut out = vec![];
    let mut code = false;
    for l in doc.lines() {
        if l.starts_with("~~~") || l.starts_with("```") {
            code = !code;
        }
        if code || l.starts_with('#') || l.starts_with("- [`") {
            out.push(l.to_string());
            continue;
        }
        let mut line = String::new();
        for (n, piece) in l.split('`').enumerate() {
            if n > 0 {
                line.push('`');
            }
            line += piece;
        }
        let pieces: Vec<&str> = l.split('`').collect();
        if pieces.len() % 2 == 1 {
            line.clear();
            for (n, piece) in pieces.iter().enumerate() {
                if n % 2 == 0 {
                    line += piece;
                    continue;
                }
                let name = piece.split('(').next().unwrap_or(piece);
                let whole = name.len() == piece.len() || piece.ends_with(')');
                let good =
                    whole && name.len() > 2 && !own.contains(name) && !pieces[n - 1].ends_with('[');
                match targets
                    .get(name)
                    .filter(|_| good && !piece.contains(['[', ']']))
                {
                    Some(t) => {
                        used.insert(
                            piece.to_string(),
                            if t.field {
                                format!("field@{}", t.path)
                            } else {
                                t.path.clone()
                            },
                        );
                        let _ = write!(line, "[`{piece}`]");
                    }
                    None => {
                        let _ = write!(line, "`{piece}`");
                    }
                }
            }
        }
        out.push(line);
    }
    if used.is_empty() {
        return doc.to_string();
    }
    out.push(String::new());
    for (n, path) in used {
        out.push(format!("[`{n}`]: {path}"));
    }
    out.join("\n")
}

// ----------------------------------------------------------------------- the files by hand

/// The names that a `use` brings in, with their paths.
fn leaves(tree: &syn::UseTree, path: &str, to: &mut HashMap<String, String>) {
    match tree {
        syn::UseTree::Path(p) => leaves(&p.tree, &format!("{path}{}::", p.ident), to),
        syn::UseTree::Name(n) => drop(to.insert(n.ident.to_string(), format!("{path}{}", n.ident))),
        syn::UseTree::Group(g) => g.items.iter().for_each(|t| leaves(t, path, to)),
        _ => {}
    }
}

fn words(text: &str) -> Set {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .map(str::to_string)
        .collect()
}

struct Edits<'a> {
    places: &'a Places,
    /// What other files by hand use, and what `main` does, which is another crate.
    elsewhere: &'a Set,
    main: &'a Set,
    /// Whether `self` is the program.
    program: bool,
    /// Text to put before a position, or in place of a range.
    list: Vec<(std::ops::Range<usize>, String)>,
}

impl Edits<'_> {
    fn open(&mut self, vis: &syn::Visibility, name: &syn::Ident, start: Span) {
        let name = name.to_string();
        let new = if self.main.contains(&name) {
            "pub "
        } else {
            "pub(crate) "
        };
        if matches!(vis, syn::Visibility::Inherited)
            && (self.main.contains(&name) || self.elsewhere.contains(&name))
        {
            let at = start.byte_range().start;
            self.list.push((at..at, new.into()));
        }
    }
    /// A type may show in the fields and routines that others use, so all are open.
    fn open_type(&mut self, vis: &syn::Visibility, start: Span) {
        if matches!(vis, syn::Visibility::Inherited) {
            let at = start.byte_range().start;
            self.list.push((at..at, "pub ".into()));
        }
    }
    fn object(&self, e: &syn::Expr) -> bool {
        // `tex` is the program in `main`.
        (is_self(e) && self.program)
            || matches!(e, syn::Expr::Path(p) if p.path.get_ident().is_some_and(|i| *i == self.places.program.to_lowercase()))
    }
    fn insert(&mut self, base: &syn::Expr, state: &str) {
        use syn::spanned::Spanned;
        let at = base.span().byte_range().end;
        self.list.push((at..at, format!(".{state}")));
    }
}

impl<'a> Visit<'a> for Edits<'_> {
    fn visit_expr_field(&mut self, e: &'a syn::ExprField) {
        if let (true, syn::Member::Named(n)) = (self.object(&e.base), &e.member) {
            if let Some(s) = self.places.var_state.get(&n.to_string()).cloned() {
                self.insert(&e.base, &s);
            }
        }
        syn::visit::visit_expr_field(self, e);
    }
    fn visit_expr_method_call(&mut self, e: &'a syn::ExprMethodCall) {
        if self.object(&e.receiver) {
            match self.places.homes.get(&e.method.to_string()).cloned() {
                Some(Home::State(s)) => self.insert(&e.receiver, &s),
                Some(Home::Function) => {
                    use syn::spanned::Spanned;
                    self.list.push((
                        e.receiver.span().byte_range().start..e.method.span().byte_range().start,
                        String::new(),
                    ));
                }
                _ => {}
            }
        }
        syn::visit::visit_expr_method_call(self, e);
    }
    fn visit_macro(&mut self, m: &'a syn::Macro) {
        // The arguments of `assert!` and its like are expressions.
        let parser = syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
        if let Ok(args) = m.parse_body_with(parser) {
            let mut inner = Edits {
                places: self.places,
                elsewhere: self.elsewhere,
                main: self.main,
                program: self.program,
                list: vec![],
            };
            for a in &args {
                inner.visit_expr(a);
            }
            self.list.extend(inner.list);
        }
    }
    fn visit_item_static(&mut self, i: &'a syn::ItemStatic) {
        self.open(&i.vis, &i.ident, i.static_token.span);
    }
    fn visit_item_fn(&mut self, i: &'a syn::ItemFn) {
        self.open(
            &i.vis,
            &i.sig.ident,
            i.sig.constness.map_or(i.sig.fn_token.span, |c| c.span),
        );
        syn::visit::visit_item_fn(self, i);
    }
    fn visit_item_struct(&mut self, i: &'a syn::ItemStruct) {
        self.open_type(&i.vis, i.struct_token.span);
        syn::visit::visit_item_struct(self, i);
    }
    fn visit_item_enum(&mut self, i: &'a syn::ItemEnum) {
        self.open_type(&i.vis, i.enum_token.span);
    }
    fn visit_item_const(&mut self, i: &'a syn::ItemConst) {
        self.open(&i.vis, &i.ident, i.const_token.span);
    }
    fn visit_field(&mut self, i: &'a syn::Field) {
        if let Some(n) = &i.ident {
            self.open(&i.vis, n, n.span());
        }
    }
    fn visit_item_impl(&mut self, i: &'a syn::ItemImpl) {
        if i.trait_.is_none() {
            for f in &i.items {
                if let syn::ImplItem::Fn(f) = f {
                    self.open(
                        &f.vis,
                        &f.sig.ident,
                        f.sig.constness.map_or(f.sig.fn_token.span, |c| c.span),
                    );
                }
            }
        }
        self.program = self_type(i) == self.places.program;
        syn::visit::visit_item_impl(self, i);
        self.program = false;
    }
}

fn edit(text: &str, places: &Places, elsewhere: &Set, main: &Set) -> Result<String> {
    let file = syn::parse_file(text)?;
    let mut e = Edits {
        places,
        elsewhere,
        main,
        program: false,
        list: vec![],
    };
    e.visit_file(&file);
    let mut list = e.list;
    list.sort_by_key(|x| (x.0.start, x.0.end));
    let mut out = text.to_string();
    for (range, new) in list.into_iter().rev() {
        out.replace_range(range, &new);
    }
    Ok(out)
}

/// The comment that a file by hand starts with, which is about its module, and the rest.
fn header(text: &str) -> (String, String) {
    let text = text.trim_start();
    let is_header = |l: &&str| l.starts_with("//") && !l.starts_with("///");
    let about = text.lines().take_while(is_header);
    let about = about.map(|l| l.trim_start_matches("//").trim_start().to_string() + "\n");
    let rest = text.lines().skip_while(is_header);
    let rest = rest.fold(String::new(), |t, l| t + l + "\n");
    (about.collect(), rest.trim_start().to_string() + "\n")
}

// ------------------------------------------------------------------------------- the check

/// The same for a file by hand, whose text stays, except for paths and visibility.
fn check_by_hand(before: &str, after: &str, places: &Places) -> Result<()> {
    let states = places
        .var_state
        .values()
        .map(|s| (s.clone(), s.clone()))
        .collect();
    let functions = places
        .homes
        .iter()
        .filter(|h| *h.1 == Home::Function)
        .map(|h| h.0.clone())
        .collect();
    let plain = |text: &str| -> Result<Vec<String>> {
        let mut items = syn::parse_file(text)?.items;
        for i in &mut items {
            NoVisibility.visit_item_mut(i);
            match i {
                syn::Item::Impl(x) if self_type(x) == places.program => {
                    Undo {
                        states: &states,
                        functions: &functions,
                        own: None,
                    }
                    .visit_item_impl_mut(x);
                }
                _ => {}
            }
        }
        Ok(items.into_iter().map(printed).collect())
    };
    let (before, after) = (plain(before)?, plain(after)?);
    match before.iter().zip(&after).find(|x| x.0 != x.1) {
        Some((b, a)) => Err(format!("changed:\n{b}\n{a}").into()),
        None if before.len() != after.len() => Err("items were lost".into()),
        None => Ok(()),
    }
}

struct NoVisibility;

impl VisitMut for NoVisibility {
    fn visit_visibility_mut(&mut self, v: &mut syn::Visibility) {
        *v = syn::Visibility::Inherited;
    }
}

/// Reads the files back, undoes the regrouping, and compares every routine, item and
/// variable with the original.
fn check(plan: &Plan, input: &syn::File, files: &BTreeMap<String, String>) -> Result<usize> {
    let states: BTreeMap<String, String> = plan
        .modules
        .iter()
        .flat_map(|m| &m.states)
        .map(|s| (s.name.clone(), s.field.clone()))
        .collect();
    let mut before = Inventory::default();
    before.file(plan, &states, &input.items, false);
    let mut after = Inventory::default();
    let mut functions = Set::new();
    let by_hand: Set = plan
        .modules
        .iter()
        .filter(|m| !m.files.is_empty())
        .map(|m| format!("src/{}.rs", m.path.replace("::", "/")))
        .collect();
    let mut parsed = vec![];
    for (path, text) in files {
        if path == "src/main.rs" {
            continue;
        }
        let file = syn::parse_file(text)?;
        for i in &file.items {
            if let syn::Item::Fn(f) = i {
                let name = f.sig.ident.to_string();
                if before.items.contains_key(&format!("routine {name}")) {
                    functions.insert(name);
                }
            }
        }
        parsed.push((path, file));
    }
    after.functions = functions;
    for (path, file) in &parsed {
        after.file(plan, &states, &file.items, true);
        if let (Some(new), false) = (
            after.items.keys().find(|k| !before.items.contains_key(*k)),
            by_hand.contains(*path),
        ) {
            return Err(format!("{new} is new").into());
        }
        after.items.retain(|k, _| before.items.contains_key(k));
    }
    for (name, tokens) in &before.items {
        match after.items.get(name) {
            None => return Err(format!("{name} was lost").into()),
            Some(t) if t != tokens => return Err(format!("{name} changed:\n{tokens}\n{t}").into()),
            _ => {}
        }
    }
    Ok(before.items.len())
}

#[derive(Default)]
struct Inventory {
    items: BTreeMap<String, String>,
    functions: Set,
}

impl Inventory {
    fn file(
        &mut self,
        plan: &Plan,
        states: &BTreeMap<String, String>,
        items: &[syn::Item],
        regrouped: bool,
    ) {
        for item in items {
            let mut item = item.clone();
            NoDocs.visit_item_mut(&mut item);
            match item {
                syn::Item::Mod(m) => self.file(
                    plan,
                    states,
                    &m.content.map(|c| c.1).unwrap_or_default(),
                    regrouped,
                ),
                syn::Item::Use(_) => {}
                syn::Item::Impl(i)
                    if i.trait_.is_none()
                        && (self_type(&i) == plan.program
                            || states.contains_key(&self_type(&i))) =>
                {
                    let own = states.get(&self_type(&i)).cloned();
                    for f in i.items {
                        if let syn::ImplItem::Fn(mut f) = f {
                            if f.sig.ident == "new" {
                                self.inits(&f.block, None);
                                continue;
                            }
                            if regrouped {
                                Undo {
                                    states,
                                    functions: &self.functions,
                                    own: own.clone(),
                                }
                                .visit_block_mut(&mut f.block);
                            }
                            self.routine(f.sig, &f.block);
                        }
                    }
                }
                syn::Item::Fn(mut f) if self.functions.contains(&f.sig.ident.to_string()) => {
                    f.sig.inputs.insert(0, syn::parse_quote!(&self));
                    Undo {
                        states,
                        functions: &self.functions,
                        own: None,
                    }
                    .visit_block_mut(&mut f.block);
                    self.routine(f.sig, &f.block);
                }
                syn::Item::Struct(s)
                    if s.ident == plan.program || states.contains_key(&s.ident.to_string()) =>
                {
                    let whole = regrouped && s.ident == plan.program;
                    for f in s.fields {
                        let name = f.ident.as_ref().map(|i| i.to_string()).unwrap_or_default();
                        if whole && !plan.own.contains(&name) {
                            continue;
                        }
                        self.items.insert(
                            format!("variable {name}"),
                            f.ty.to_token_stream().to_string(),
                        );
                    }
                }
                syn::Item::Impl(i)
                    if states.contains_key(&self_type(&i))
                        || (self_type(&i) == plan.program && is_default(&i)) =>
                {
                    if let Some(syn::ImplItem::Fn(f)) = i.items.first() {
                        self.inits(
                            &f.block,
                            if self_type(&i) == plan.program {
                                Some(plan.own.as_slice())
                            } else {
                                None
                            },
                        );
                    }
                }
                syn::Item::Impl(i) if self_type(&i) == plan.program => {}
                item => {
                    let kind = match &item {
                        syn::Item::Impl(i) => i
                            .trait_
                            .as_ref()
                            .map(|t| t.1.to_token_stream().to_string())
                            .unwrap_or("impl".into()),
                        _ => "item".into(),
                    };
                    self.items.insert(
                        format!("{kind} {}", name_of(&item).unwrap_or_default()),
                        printed(item),
                    );
                }
            }
        }
    }
    fn inits(&mut self, block: &syn::Block, only: Option<&[String]>) {
        if let Some(syn::Stmt::Expr(syn::Expr::Struct(s), _)) = block.stmts.last() {
            for f in &s.fields {
                let name = f.member.to_token_stream().to_string();
                if only.is_some_and(|o| !o.contains(&name)) {
                    continue;
                }
                self.items.insert(
                    format!("value of {name}"),
                    f.expr.to_token_stream().to_string(),
                );
            }
        }
    }
    fn routine(&mut self, sig: syn::Signature, block: &syn::Block) {
        // A function has no `&mut self` to lose, so the receiver is not compared.
        let name = sig.ident.to_string();
        let rest: Vec<_> = sig
            .inputs
            .iter()
            .skip(1)
            .map(|a| a.to_token_stream().to_string())
            .collect();
        let out = sig.output.to_token_stream();
        self.items.insert(
            format!("routine {name}"),
            format!(
                "({}) {out} {}",
                rest.join(", "),
                printed(syn::parse_quote!(fn f() #block))
            ),
        );
    }
}

/// Text that does not depend on where a comma ends a list.
fn printed(item: syn::Item) -> String {
    prettyplease::unparse(&syn::File {
        shebang: None,
        attrs: vec![],
        items: vec![item],
    })
}

fn is_default(i: &syn::ItemImpl) -> bool {
    i.trait_.as_ref().is_some_and(|t| t.1.is_ident("Default"))
}

struct NoDocs;

impl VisitMut for NoDocs {
    fn visit_attributes_mut(&mut self, a: &mut Vec<syn::Attribute>) {
        a.retain(|a| !a.path().is_ident("doc"));
    }
}

/// `self.memory.link(p)` back to `self.link(p)`, and `badness(t, s)` to `self.badness(t, s)`.
struct Undo<'a> {
    states: &'a BTreeMap<String, String>,
    functions: &'a Set,
    own: Option<String>,
}

impl VisitMut for Undo<'_> {
    fn visit_macro_mut(&mut self, m: &mut syn::Macro) {
        let parser = syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
        if let Ok(mut args) = m.parse_body_with(parser) {
            args.iter_mut().for_each(|a| self.visit_expr_mut(a));
            m.tokens = args.to_token_stream();
        }
    }
    fn visit_expr_mut(&mut self, e: &mut syn::Expr) {
        let inner = match e {
            syn::Expr::Field(f) => match (&*f.base, &f.member) {
                (b, syn::Member::Named(n)) if is_self(b) && self.own.is_none() => {
                    self.states.values().any(|s| n == s)
                }
                _ => false,
            },
            _ => false,
        };
        if inner {
            *e = syn::parse_quote!(self);
            return;
        }
        syn::visit_mut::visit_expr_mut(self, e);
        if let syn::Expr::Call(c) = e {
            if let syn::Expr::Path(p) = &*c.func {
                if let Some(f) = p
                    .path
                    .get_ident()
                    .filter(|f| self.functions.contains(&f.to_string()))
                {
                    let args = &c.args;
                    *e = syn::parse_quote!(self.#f(#args));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = "about A demo.\nprogram Demo\nmaybe gone\n\
        mod store | The store\n  parts 1\n  state store Store *\n\
        mod store::tools | Tools\n  parts 2\n  file hand.rs\n  state log Log lines gone\n";
    const PRELUDE: &str = "// Demo\n\n#![forbid(unsafe_code)]\n\nuse pascal_rt::*;\n";
    const PROGRAM: &str = r#"
        pub struct Demo {
            /// §1
            pub mem: i32,
            /// §2
            pub lines: i32,
        }
        impl Demo {
            pub fn new() -> Self { Demo { mem: 1, lines: 0 } }
            pub fn entry(_: i32) {}
        }
        pub mod part_01 {
            //! Part 1: Storing
            //!
            //! # §1
            //!
            //! The variable `mem` is set by `set`.
            use super::*;
            impl Demo {
                /// Sets it.
                ///
                /// §1
                pub fn set(&mut self, x: i32) { self.mem = self.twice(x); }
                pub fn main_program(&mut self) { self.set(3); self.note(); }
            }
        }
        pub mod part_02 {
            //! Part 2: Tools
            use super::*;
            impl Demo {
                /// §2
                pub fn twice(&mut self, x: i32) -> i32 { 2 * x }
                pub fn note(&mut self) { self.lines += 1; assert!(self.mem > 0); }
            }
        }
    "#;
    const HAND: &str = "// Kept.\nimpl Demo {\n    fn both(&mut self) -> i32 {\n        // Kept too.\n        assert!(self.mem > 0);\n        self.twice(self.lines)\n    }\n}\n";

    fn run(plan: &str) -> Result<BTreeMap<String, String>> {
        let input = syn::parse_file(&(PRELUDE.to_string() + PROGRAM))?;
        let plan = read_plan(plan)?;
        let (files, _) = regroup(
            &plan,
            "demo",
            PRELUDE,
            &input,
            &[("hand.rs".into(), HAND.into())],
            "fn main() {}\n",
        )?;
        check(&plan, &input, &files)?;
        Ok(files)
    }

    #[test]
    fn a_routine_goes_where_its_variables_are() {
        let files = run(PLAN).unwrap();
        let (store, tools) = (&files["src/store.rs"], &files["src/store/tools.rs"]);
        assert!(store.contains("impl Store {\n    /// Sets it."), "{store}");
        assert!(store.contains("self.mem = twice(x);"), "{store}");
        assert!(store.contains("self.store.set(3);"), "{store}");
        assert!(
            store.contains("//! The variable [`mem`] is set by [`set`]."),
            "{store}"
        );
        assert!(tools.contains("pub fn twice(x: i32) -> i32 {"), "{tools}");
        // The files by hand keep their text.
        assert!(tools.contains("        // Kept too.\n        assert!(self.store.mem > 0);\n        twice(self.log.lines)\n"), "{tools}");
        assert!(tools.starts_with("//! Tools.\n//!\n//! Kept.\n"), "{tools}");
        assert!(files["src/lib.rs"].contains("pub log: Log"));
    }

    #[test]
    fn a_plan_has_to_fit_the_program() {
        let error = |plan: &str| run(plan).unwrap_err().to_string();
        assert!(error(&PLAN.replace("  parts 2\n", "")).contains("part 2 has no module"));
        assert!(
            error(&PLAN.replace("  parts 1\n", "  parts 1\n  take nothing\n"))
                .contains("the program has no nothing")
        );
        assert!(
            error(&PLAN.replace("Log lines", "Log")).contains("without a structure: [\"lines\"]")
        );
        assert!(error(&PLAN.replace("Store *", "Store * lines")).contains("in two structures"));
        assert!(error(&PLAN.replace("maybe gone\n", "")).contains("gone"));
    }

    #[test]
    fn a_change_is_noticed() {
        let input = syn::parse_file(&(PRELUDE.to_string() + PROGRAM)).unwrap();
        let mut files = run(PLAN).unwrap();
        let store = files.get_mut("src/store.rs").unwrap();
        *store = store.replace("set(3)", "set(4)");
        let error = check(&read_plan(PLAN).unwrap(), &input, &files)
            .unwrap_err()
            .to_string();
        assert!(error.contains("routine main_program changed"), "{error}");
    }
}
