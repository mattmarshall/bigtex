// Puts the C and C++ of TeX Live's pdfTeX into the translated TeX, as methods of it. //rust/texlive_c:pdftex_c runs
// this: `c_to_rust` of rules_lang reads the C with Clang and gives its trees, and the lowering that `reader` has.
import fs from "node:fs";

/**
 * inputs: `tex` is pdftex.web in Rust, without anything of //rust/programs. The other names are files of
 * //rust/programs, which have what is not in the C or not in pdftex.web.
 * The result is pdftex_c.rs and memory.rs.
 */
export function lower({ units, reader, inputs }) {
  const read = name => fs.readFileSync(inputs[name], "utf8");
  // The string pool is one very long line that nothing here needs.
  const tex = read("tex").replace(/^ *pub const POOL:.*$/m, "");
  const externals = read("externals");
  const byHand = ["clock", "search", "regex"].map(read).join("\n") + externals;
  const [helpers, externalTrait] = externals.split("impl External for Tex {");

  /** web2c drops the underscores of a WEB name, and makes it lower case. */
  const web2c = name => name.replaceAll("_", "").toLowerCase();

  // What the C can use of TeX: its variables and its routines. web2c puts a z before a routine with parameters.
  const variables = {}, functions = {};
  for (const [, name, type] of /pub struct Tex[^{]*\{([\s\S]*?)\n\}/.exec(tex)[1].matchAll(/^    pub (\w+): (.*),$/gm)) {
    const array = /^Box<\[(.*)\]>$|^\[(.*); .*\]$/.exec(type);
    variables[web2c(name)] = { place: "self." + name, type: array ? array[1] ?? array[2] : type, array: !!array };
  }
  for (const [, name, params, returns] of tex.matchAll(/^ +pub fn (\w+)\(\s*&mut self,?\s*([^{}]*?),?\s*\)(?: -> (.*?))? \{$/gm)) {
    const types = params ? params.replace(/\s+/g, " ").split(/, (?=(?:mut )?\w+: )/).map(param => param.split(": ")[1]) : [];
    functions[web2c(name)] = functions["z" + web2c(name)] = { call: "self." + name, params: types, returns };
  }

  // The types of quantities, such as `Pointer`. The C has numbers.
  const kinds = Object.fromEntries([...tex.matchAll(/^pub struct (\w+)\(pub (\w+)\);$/gm)].map(([, name, type]) => [name, type]));

  // Variables that are not in pdftex.web, or that the C sees otherwise.
  const constants = Object.fromEntries([...tex.matchAll(/^ *pub const (\w+): (\w+) = /gm)].map(([, name, type]) => [name, type]));
  Object.assign(variables.nameoffile, { origin: 1, copy: "self.name_of_file_copy()" });
  Object.assign(variables.objtab, { fields: { int0: "i32", int1: "i32", int2: "i32", int3: "i32", int4: "i32" } });
  Object.assign(variables, {
    fmtfile: { place: "FMT_FILE", type: "Ptr<GzFileS>" },
    fontmax: { place: "FONT_MAX", type: constants.FONT_MAX },
    iniversion: { place: "INI_VERSION", type: "bool" },
    k: { place: "self.external.k", type: "u8" },
    kpathsea_version_string: { place: "self.external.kpathsea_version", type: "Ptr<i8>" },
    kpse_def_inst: { place: "self.external.kpse", type: "i32", fields: { invocation_name: "Ptr<i8>", debug: "u32" } },
    pdfbuf: { place: "self.pdf_buffer()", type: "u8", array: "lent", copy: "self.pdf_buffer_copy()" },
    pdffile: { place: "PDF_FILE", type: "Ptr<IoFile>" },
    poolsize: { place: "POOL_SIZE", type: constants.POOL_SIZE },
    ptexbanner: { place: "self.external.banner", type: "Ptr<i8>" },
    start_time_str: { memory: "self.external.start_time" },
    stderr: { place: "STDERR", type: "Ptr<IoFile>" },
    stdout: { place: "STDOUT", type: "Ptr<IoFile>" },
    versionstring: { place: "self.external.version_string", type: "Ptr<i8>" },
  });

  // Routines that pdftex_externals.rs has: of TeX Live's texmfmp.c and utils.c, of kpathsea, of the C library.
  const own = ("makecstring makecfilename getnullstr open_input find_input_file do_dump do_undump initstarttime convertStringToHexString " +
    "recorder_record_input getpwnam getpwuid getuid removepdffile xfwrite xfflush round " +
    "kpse_find_file kpse_find_glyph kpse_magstep_fix kpse_bitmap_tolerance regcomp regexec regerror regfree longjmp exit abort").split(" ");
  for (const name of own) {
    const signature = new RegExp("^    fn " + name + "\\(&mut self(?:, [^)]*)?\\)(?: -> (.*?))? \\{", "m").exec(helpers);
    if (!signature) throw new Error("pdftex_externals.rs has no " + name);
    functions[name === "round" ? "zround" : name] = { call: "self." + name, params: null, returns: signature[1] };
  }

  // xpdf is C++, and so is the file that reads PDF pages with it. This makes C of them, as trees of Clang's.
  const texts = new Map();
  const c = reader.lowerClasses(units, {
    source: file => texts.get(file) ?? texts.set(file, fs.readFileSync(file)).get(file),
    roots: new Set(["read_pdf_info", "write_epdf", "epdf_delete", "epdf_check_mem"]),
  });
  const lowered = reader.lowerProgram(c.units, {
    receiver: "Tex",
    memory: "self.external.c.memory",
    globals: "self.external.c",
    library: new Set([...reader.library].filter(name => !own.includes(name))),
    // These have a part that pdftex_externals.rs does itself.
    skip: new Set([...own, "writestreamlength", "allocvffnts"]),
    taken: new Set([...(tex + byHand).matchAll(/^ +(?:pub )?fn (\w+)/gm)].map(([, name]) => name)),
    outside: { variables, functions, kinds },
    texts: [...externals.matchAll(/c!\(b"(.*?)"\)/g)].map(([, text]) => Buffer.from(text)),
  });
  const failures = [...c.failures, ...lowered.failures];
  if (failures.length) throw new Error(failures.map(({ unit, name, message }) => unit + ": " + name + ": " + message).join("\n"));

  // The routines of the trait `External` that are in C. The C has an int where pdftex.web has a boolean.
  const inC = new Map(lowered.functions.map(({ name, code }) => {
    const [, params, returns] = /fn \w+\(&mut self(?:, )?(.*?)\)(?: -> (.*?))? \{$/m.exec(code);
    return [web2c(name.replace(/^c_/, "")), { name, params: params ? params.split(", ").map(param => param.split(": ")[1]) : [], returns }];
  }));
  const written = new Set([...externalTrait.matchAll(/^    fn (\w+)/gm)].map(([, name]) => name));
  const calls = [];
  for (const [, name, list, returns] of /pub trait External \{([\s\S]*?)\n\}\n/.exec(tex)[1].matchAll(/fn (\w+)\(([^)]*)\)(?: -> (\w+))? \{/g)) {
    if (written.has(name)) continue;
    const c = inC.get(web2c(name)) ?? inC.get("z" + web2c(name));
    if (!c) throw new Error("Nothing defines " + name);
    const params = list.split(",").map(param => param.trim()).filter(Boolean).slice(1);
    const passed = params.map((param, i) => {
      const [argument, type] = param.split(": ");
      return type === c.params[i] ? argument : type === "bool" ? argument + ".into()" : argument + " as " + c.params[i];
    });
    const call = "self." + c.name + "(" + passed.join(", ") + ")";
    const converted = !returns || returns === c.returns ? call : returns === "bool" ? call + " != 0" : call + " as " + returns;
    calls.push("fn " + name + "(" + ["&mut self", ...params].join(", ") + ")" + (returns ? " -> " + returns : "") + " {\n    " + converted + "\n}");
  }

  // One block for each C file. The lines `// File:` are where //rust/export divides the text into files.
  const byUnit = new Map();
  for (const { unit, code } of lowered.functions) byUnit.set(unit, [...byUnit.get(unit) ?? [], code]);

  return [[
    "// The C and C++ of TeX Live's pdfTeX, with what they use of xpdf, libpng, zlib", "// and libmd5, as Rust, by //rust/texlive_c:pdftex_c.", "",
    "// File: texts.rs", "", lowered.texts, "", "// File: records.rs", "", lowered.records, "", "// File: state.rs", "",
    reader.state("CState", { ...lowered.globals, start: lowered.globals.start.map(line => line.replaceAll("self.external.c.", "self.")) }), "",
    "// File: dispatch.rs", "", lowered.dispatchers, "",
    ...[...byUnit].flatMap(([unit, codes]) => ["// File: " + unit + ".rs", "", "impl Tex {", codes.map(code => reader.indent([code])).join("\n\n"), "}", ""]),
    "// File: externals.rs", "",
    "/// The routines of the trait `External` that are in C.", "macro_rules! c_externals {", "    () => {",
    calls.map(code => reader.indent([reader.indent([code])])).join("\n\n"), "    };", "}", "",
  ].join("\n"), reader.runtime];
}
