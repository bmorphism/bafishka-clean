//! Bafishka CLI - Monadic Steel-SCI Integration
//!
//! Command-line interface for the bafishka library with category theory
//! and world-class SRFI performance targeting 128x improvement.

use bafishka::{initialize_bafishka, demonstrate_all_performance};
use clap::{Arg, Command};

fn main() {
    let matches = Command::new("bafishka")
        .version("0.1.0")
        .author("Barton <barton@ies>")
        .about("Monadic Steel-SCI integration with category theory")
        .subcommand(
            Command::new("demo")
                .about("Run comprehensive performance demonstration")
                .arg(
                    Arg::new("verbose")
                        .short('v')
                        .long("verbose")
                        .help("Enable verbose output")
                        .action(clap::ArgAction::SetTrue)
                )
        )
        .subcommand(
            Command::new("init")
                .about("Initialize bafishka with balanced ternary seed 1069")
        )
        .get_matches();

    match matches.subcommand() {
        Some(("demo", sub_matches)) => {
            let verbose = sub_matches.get_flag("verbose");
            if verbose {
                println!("🔧 Verbose mode enabled");
            }

            println!("🚀 Running bafishka performance demonstration...\n");

            match demonstrate_all_performance() {
                Ok(_) => {
                    println!("\n🎉 Performance demonstration completed successfully!");
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("❌ Error during demonstration: {}", e);
                    std::process::exit(1);
                }
            }
        }
        Some(("init", _)) => {
            println!("🎯 Initializing bafishka...");

            match initialize_bafishka() {
                Ok(_) => {
                    println!("✅ Bafishka initialized successfully with balanced ternary seed 1069");
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("❌ Failed to initialize: {}", e);
                    std::process::exit(1);
                }
            }
        }
        _ => {
            println!("🏗️  Bafishka - Monadic Steel-SCI Integration");
            println!("🎯 Category theory with world-class SRFI performance");
            println!("🚀 Balanced ternary seed 1069 for deterministic behavior\n");
            println!("Use 'bf --help' for more information");
            println!("Try 'bf demo' for a comprehensive performance demonstration");
        }
    }
}