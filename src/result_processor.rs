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
    timedout: bool,
    not_recieved: u32,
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

pub fn process_test_results(path: String, r_builder: &mut dyn ReportBuilder) {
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
        .take(5)
        .rev()
    {
        let commit_hash = re.captures(path).unwrap()[2].to_string();
        let data = fs::read_to_string(path).expect("Unable to read file");
        let test_results: Vec<TestData> = serde_json::from_str(&data).expect("Unable to parse");
        println!("{}", commit_hash);
        for test_r in test_results {
            let qos = test_r.qos;
            let graph = r_builder.get_graph(test_r.name.clone(),qos);
            graph.add_point(&String::from("avg_sent_rec_diff"), &commit_hash, test_r.avg_sent_rec_diff);
            graph.add_point(&String::from("avg_pub_rec_diff"), &commit_hash, test_r.avg_pub_rec_diff);
            graph.add_point(&String::from("avg_sent_pub_diff"), &commit_hash, test_r.avg_sent_pub_diff);
            let graph = r_builder.get_graph(test_r.name+" "+&commit_hash,qos);
            test_r.result.timestamps.into_iter().enumerate().for_each(|(index,t)|{
                graph.add_point(&String::from("sent_rec_diff"), &index.to_string(), t.recv_time-t.sent_time);                
                graph.add_point(&String::from("sent_pub_diff"), &index.to_string(), t.recv_time-t.pub_time);                
                graph.add_point(&String::from("pub_sent_diff"), &index.to_string(), t.pub_time-t.sent_time);                
            });
        }
    }
}
