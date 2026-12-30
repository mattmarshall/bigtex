use pltotf::Pltotf;
use pltotf::args::arguments;
use pascal_rt::*;

fn main() {
    let [pl, tfm] = arguments("pltotf FILE.pl FILE.tfm");
    let mut pltotf = Pltotf::default();
    pltotf.files.pl_file.bind(pl);
    pltotf.files.tfm_file.bind(tfm);
    run(&mut pltotf, Pltotf::main_program, Pltotf::entry);
}
