use weave::Weave;
use weave::config::HARMLESS_MESSAGE;
use weave::args::arguments;
use pascal_rt::*;

fn main() {
    let [web, change, tex] = arguments("weave FILE.web FILE.ch FILE.tex");
    let mut weave = Weave::default();
    weave.files.web_file.bind(web);
    weave.files.change_file.bind(change);
    weave.files.tex_file.bind(tex);
    run(&mut weave, Weave::main_program, Weave::entry);
    println!();
    // Leaving this way runs no destructors, and the files are closed by theirs.
    let failed = weave.errors.history > HARMLESS_MESSAGE;
    drop(weave);
    std::process::exit(failed.into());
}
