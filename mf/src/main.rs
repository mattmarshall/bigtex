use mf::Mf;
use mf::strings::POOL;
use mf::errors::WARNING_ISSUED;
use pascal_rt::*;

/// `mf [FIRST LINE]`
fn main() {
    let mut mf = Mf::default();
    mf.strings.pool_file.bind_bytes(POOL);
    let line = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if !line.is_empty() {
        mf.input.term_in.bind_bytes((line + "\n").into_bytes());
    }
    run(&mut mf, Mf::main_program, Mf::entry);
    if mf.printer.term_offset > 0 {
        println!();
    }
    // Leaving this way runs no destructors, and the files are closed by theirs.
    let failed = mf.errors.history > WARNING_ISSUED;
    drop(mf);
    std::process::exit(failed.into());
}
