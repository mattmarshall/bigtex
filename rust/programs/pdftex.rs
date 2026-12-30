
/// `tex [FIRST LINE]`
///
/// TeX reads its first line from the arguments, or from the terminal when there
/// are none. It looks for files in the directories of `TEXINPUTS`, `TEXFONTS`
/// and `TEXFORMATS`.
fn main() {
    let mut tex = Tex::new();
    tex.pool_file.bind_bytes(POOL);
    let line = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if !line.is_empty() {
        tex.term_in.bind_bytes((line + "\n").into_bytes());
    }
    run_across(Exit::Label(0), |exit| tex.go_on(exit));
    if tex.term_offset > 0 {
        println!();
    }
    // Leaving this way runs no destructors, and the files are closed by theirs.
    let failed = tex.history > WARNING_ISSUED;
    drop(tex);
    std::process::exit(failed.into());
}
