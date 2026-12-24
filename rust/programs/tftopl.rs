
fn main() {
    let [tfm, pl] = arguments("tftopl FILE.tfm FILE.pl");
    let mut tftopl = Tftopl::new();
    tftopl.tfm_file.bind(tfm);
    tftopl.pl_file.bind(pl);
    run(&mut tftopl, Tftopl::main_program, Tftopl::entry);
}
