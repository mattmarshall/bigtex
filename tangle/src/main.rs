use tangle::Tangle;
use tangle::config::HARMLESS_MESSAGE;
use tangle::args::arguments;
use pascal_rt::*;

fn main() {
    let [web, change, pascal, pool] = arguments("tangle FILE.web FILE.ch FILE.p FILE.pool");
    let mut tangle = Tangle::default();
    tangle.files.web_file.bind(web);
    tangle.files.change_file.bind(change);
    tangle.files.pascal_file.bind(pascal);
    tangle.files.pool.bind(pool);
    run(&mut tangle, Tangle::main_program, Tangle::entry);
    println!();
    // Leaving this way runs no destructors, and the files are closed by theirs.
    let failed = tangle.errors.history > HARMLESS_MESSAGE;
    drop(tangle);
    std::process::exit(failed.into());
}
