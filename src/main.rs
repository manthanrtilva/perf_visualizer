pub(crate) mod report_builder_chartjs;
pub(crate) mod report_builder_plotly;
mod result_processor;
mod report_builder;
use clap::Parser;

use crate::report_builder::ReportBuilder;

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
    // let mut r_builder = report_builder_chartjs::build();
    let mut r_builder = report_builder_plotly::build();
    result_processor::process_test_results(args.path, &mut r_builder);
    r_builder.generate(&args.output);
}
