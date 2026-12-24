
/// `dvitype FILE.dvi`
///
/// The description goes to standard output. DVItype asks its questions on
/// standard error and reads the answers from standard input.
fn main() {
    let [dvi] = arguments("dvitype FILE.dvi");
    let mut dvitype = Dvitype::new();
    dvitype.dvi_file.bind(dvi);
    dvitype.term_in.bind_terminal();
    dvitype.term_out.bind_errors();
    run(&mut dvitype, Dvitype::main_program, Dvitype::entry);
}
