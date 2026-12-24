
fn main() {
    let [web, change, pascal, pool] = arguments("tangle FILE.web FILE.ch FILE.p FILE.pool");
    let mut tangle = Tangle::new();
    tangle.web_file.bind(web);
    tangle.change_file.bind(change);
    tangle.pascal_file.bind(pascal);
    tangle.pool.bind(pool);
    run(&mut tangle, Tangle::main_program, Tangle::entry);
    println!();
    // Leaving this way runs no destructors, and the files are closed by theirs.
    let failed = tangle.history > HARMLESS_MESSAGE;
    drop(tangle);
    std::process::exit(failed.into());
}
