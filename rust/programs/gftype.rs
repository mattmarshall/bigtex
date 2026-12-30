
/// `gftype FILE.gf`
///
/// The description goes to standard output. GFtype asks its questions on
/// standard error and reads the answers from standard input.
fn main() {
    let [gf] = arguments("gftype FILE.gf");
    let mut gftype = Gftype::new();
    gftype.gf_file.bind(gf);
    gftype.term_in.bind_terminal();
    gftype.term_out.bind_errors();
    run(&mut gftype, Gftype::main_program, Gftype::entry);
    // GFtype never ends its last line. Pascal did that when the program was over.
    println!();
}
