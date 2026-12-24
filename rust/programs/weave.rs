
fn main() {
    let [web, change, tex] = arguments("weave FILE.web FILE.ch FILE.tex");
    let mut weave = Weave::new();
    weave.web_file.bind(web);
    weave.change_file.bind(change);
    weave.tex_file.bind(tex);
    run(&mut weave, Weave::main_program, Weave::entry);
    println!();
    // Leaving this way runs no destructors, and the files are closed by theirs.
    let failed = weave.history > HARMLESS_MESSAGE;
    drop(weave);
    std::process::exit(failed.into());
}
