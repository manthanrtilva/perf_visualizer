mod report_builder;
mod result_processor;

use clap::Parser;

/// Simple program to greet a person
#[derive(Parser, Debug)]
struct Args {
    /// Output result file
    #[arg(short)]
    output: String,

    /// Path to test result jason
    #[arg(short)]
    path: String,
}

fn main() {
    let args = Args::parse();
    let mut r_builder = report_builder::build();
    result_processor::process_test_results(args.path, &mut r_builder);
    r_builder.generate(&args.output);
}
