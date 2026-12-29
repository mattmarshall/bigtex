use dvitype::Dvitype;
use dvitype::args::arguments;
use pascal_rt::*;

/// `dvitype FILE.dvi`
///
/// The description goes to standard output. DVItype asks its questions on
/// standard error and reads the answers from standard input.
fn main() {
    let [dvi] = arguments("dvitype FILE.dvi");
    let mut dvitype = Dvitype::default();
    dvitype.files.dvi_file.bind(dvi);
    dvitype.options.term_in.bind_terminal();
    dvitype.options.term_out.bind_errors();
    run(&mut dvitype, Dvitype::main_program, Dvitype::entry);
}
