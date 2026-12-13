#![allow(dead_code, unused_imports)]
include!(concat!(env!("OUT_DIR"), "/zhiyilink_bundle.rs"));

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let res = run_cli(&args);
    if !res.output.is_empty() {
        println!("{}", res.output);
    }
    std::process::exit(res.exit_code);
}
