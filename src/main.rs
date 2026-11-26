
pub mod parser;
pub mod exec;

use parser::parameters::{Parameters};
use exec::engine::{Engine};
use std::io::BufRead;
use std::env;
use std::net::Ipv4Addr;



fn main() -> Result<(), String> {

    let args = env::args().skip(1);
    let param = Parameters::new_argv(args)?;
    param.print_params();
    let engine = Engine::new(param, Ipv4Addr::new(127, 0, 0, 1));
    engine.run();
    Ok(())
}


