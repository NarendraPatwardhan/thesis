use anyhow::Result;
use sys::{Runner, SUCCESS};

fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let cin: Vec<String> = std::env::args().skip(1).collect();
    let program = cin.get(0).expect("No program provided");
    let args = cin
        .iter()
        .skip(1)
        .map(|s| s.as_str())
        .collect::<Vec<&str>>();

    let wat = std::fs::read_to_string(program).expect("Failed to read file");

    let mut runner = Runner::new(&wat, args).expect("Failed to create Wasm instance");

    let rcode = runner.run();
    match rcode {
        Ok(rcode) => {
            if rcode == SUCCESS {
                let results: Vec<Vec<u8>> = runner.results()?;
                if let Some(value) = results.get(0) {
                    println!(
                        "Obtained value: {}",
                        u32::from_le_bytes(value[..4].try_into()?)
                    );
                }
            } else {
                eprintln!("Wasm program exited with an error code: {}", rcode);
            }
        }
        Err(e) => eprintln!("{:?}", e),
    }

    Ok(())
}
