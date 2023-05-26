use regex::Regex;
use std::fs;

use serde::{Deserialize, Serialize};

use crate::report_builder::ReportBuilder;

#[derive(Debug, Serialize, Deserialize)]
struct TimeStamps {
    sent_time: f64,
    pub_time: f64,
    recv_time: f64,
}
#[derive(Debug, Serialize, Deserialize)]
struct TestResult {
    timestamps: Vec<TimeStamps>,
    // payloadlen: u32,
    timedout: bool,
    not_recieved: u32,
}
#[derive(Debug, Serialize, Deserialize)]
struct ComputedResult {
    avg_rtt: f64,
    avg_real_rtt: f64,
    avg_sent_diff: f64,
    qos: u32,
    name: String,
}
#[derive(Debug, Serialize, Deserialize)]
struct TestData {
    name: String,
    count: u32,
    topic: String,
    qos: u32,
    usleep: u32,
    result: TestResult,
    avg_pub_rec_diff: f64,
    avg_sent_pub_diff: f64,
    avg_sent_rec_diff: f64,
}

pub fn process_test_results(path: String, r_builder: &mut ReportBuilder) {
    let re = Regex::new(r"(\d+)-([a-z0-9]{8})\.json$").unwrap();
    for path in fs::read_dir(path.clone())
        .unwrap()
        .filter(|r| r.is_ok())
        .filter(|r| r.as_ref().unwrap().path().is_file())
        .filter(|r| {
            re.is_match(
                r.as_ref()
                    .unwrap()
                    .file_name()
                    .into_string()
                    .unwrap()
                    .as_str(),
            )
        })
        .map(|r| {
            path.clone()
                + "/"
                + r.as_ref()
                    .unwrap()
                    .file_name()
                    .into_string()
                    .unwrap()
                    .as_str()
        })
        .collect::<Vec<_>>()
        .iter()
        .rev()
        .take(30)
        .rev()
    {
        let commit_hash = re.captures(path).unwrap()[2].to_string();
        let data = fs::read_to_string(path).expect("Unable to read file");
        let test_results: Vec<TestData> = serde_json::from_str(&data).expect("Unable to parse");
        // let mut computed_result: Vec<ComputedResult> = vec![];
        println!("{}", commit_hash);
        for test_r in test_results {
            let qos = test_r.qos;
            let name = test_r.name.clone() + " qos " + &qos.to_string();
/*
            let mut avg_rtt: f64 = 0.0;
            let mut avg_real_rtt: f64 = 0.0;
            let mut avg_sent_diff: f64 = 0.0;
            for tstamp in test_r.result.timestamps {
                avg_rtt += (tstamp.recv_time - tstamp.sent_time) as f64;
                avg_real_rtt += (tstamp.recv_time - tstamp.pub_time) as f64;
                avg_sent_diff += (tstamp.pub_time - tstamp.sent_time) as f64;
            }
            avg_rtt /= f64::from(test_r.count - test_r.result.no_rx);
            avg_real_rtt /= f64::from(test_r.count - test_r.result.no_rx);
            avg_sent_diff /= f64::from(test_r.count - test_r.result.no_rx);
            let comp = ComputedResult {
                avg_rtt,
                avg_real_rtt,
                avg_sent_diff,
                qos,
                name: name.clone(),
            };
    avg_pub_rec_diff: f64,
    avg_sent_pub_diff: f64,
    avg_sent_rec_diff: f64,
*/            
            // computed_result.push(comp);
            r_builder.add_point(
                name.clone(),
                commit_hash.clone(),
                test_r.avg_sent_rec_diff,
                test_r.avg_pub_rec_diff,
                test_r.avg_sent_pub_diff,
                qos,
            )
        }
    }
}
