use tftopl::Tftopl;
use tftopl::args::arguments;
use pascal_rt::*;

fn main() {
    let [tfm, pl] = arguments("tftopl FILE.tfm FILE.pl");
    let mut tftopl = Tftopl::default();
    tftopl.files.tfm_file.bind(tfm);
    tftopl.files.pl_file.bind(pl);
    run(&mut tftopl, Tftopl::main_program, Tftopl::entry);
}
