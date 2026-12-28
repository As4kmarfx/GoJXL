use std::{env, fs, path::Path};
fn main() {
    let a: Vec<String> = env::args().collect();
    let s = Path::new(&a[1]);
    let o = Path::new(&a[2]).join(s.file_name().unwrap());
    fs::copy(s, &o).unwrap();
    println!("{}", o.display());
}
