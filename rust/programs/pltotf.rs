
fn main() {
    let [pl, tfm] = arguments("pltotf FILE.pl FILE.tfm");
    let mut pltotf = Pltotf::new();
    pltotf.pl_file.bind(pl);
    pltotf.tfm_file.bind(tfm);
    run(&mut pltotf, Pltotf::main_program, Pltotf::entry);
}
