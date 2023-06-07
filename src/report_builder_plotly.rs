use crate::report_builder::Graph;
use crate::report_builder::Line;
use crate::report_builder::ReportBuilder;
use html_editor::operation::*;
use html_editor::{parse, Node};
use itertools::Itertools;
use multimap::MultiMap;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::prelude::*;
use std::io::BufReader;

pub struct PlotlyReportBuilder {
    graphs: BTreeMap<String, Graph>,
}

fn get_template() -> String {
    if false {
        let file = File::open("template/report_plotly.html").unwrap();
        let mut buf_reader = BufReader::new(file);
        let mut html = String::new();
        buf_reader.read_to_string(&mut html).unwrap();
        html
    } else {
        String::from(
            r###"<!doctype html>
            <html lang="en">
            
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>Performance Report</title>
                <link href="bootstrap.min.css" rel="stylesheet">
            </head>
            
            <body>
                <div class="accordion" id="reportMain">
                    <div class="accordion-item">
                        <h2 class="accordion-header" id="qos_0">
                            <button class="accordion-button" type="button" data-bs-toggle="collapse" data-bs-target="#collapseOne"
                                aria-expanded="true" aria-controls="collapseOne">
                                QoS 0 Test Result
                            </button>
                        </h2>
                        <div id="collapseOne" class="accordion-collapse collapse show" aria-labelledby="qos_0"
                            data-bs-parent="#reportMain">
                            <div class="accordion-body" id="qos_0_canvas">
                            </div>
                        </div>
                    </div>
                    <div class="accordion-item">
                        <h2 class="accordion-header" id="qos_1">
                            <button class="accordion-button collapsed" type="button" data-bs-toggle="collapse"
                                data-bs-target="#collapseTwo" aria-expanded="false" aria-controls="collapseTwo">
                                QoS 1 Test Result
                            </button>
                        </h2>
                        <div id="collapseTwo" class="accordion-collapse collapse" aria-labelledby="qos_1"
                            data-bs-parent="#reportMain">
                            <div class="accordion-body" id="qos_1_canvas">
                            </div>
                        </div>
                    </div>
                    <div class="accordion-item">
                        <h2 class="accordion-header" id="qos_2">
                            <button class="accordion-button collapsed" type="button" data-bs-toggle="collapse"
                                data-bs-target="#collapseThree" aria-expanded="false" aria-controls="collapseThree">
                                QoS 2 Test Result
                            </button>
                        </h2>
                        <div id="collapseThree" class="accordion-collapse collapse" aria-labelledby="qos_2"
                            data-bs-parent="#reportMain">
                            <div class="accordion-body" id="qos_2_canvas">
                            </div>
                        </div>
                    </div>
                </div>
                <script src="bootstrap.bundle.min.js"></script>
                <script src="plotly-latest.min.js"></script>
                <script id="exec0">
                    // Draws a Plotly chart with the given object. The object must have the following properties:
                    // - id: a string representing the id of the HTML element where the chart will be rendered.
                    // - title: a string representing the chart title.
                    // - labels: an array of strings representing the x-axis labels.
                    // - lines: an array of objects with the following properties:
                    //   - data: an array of numbers representing the y-axis data.
                    //   - label: a string representing the line label.
                    // This function does not return anything.
                    function drawPlotly(obj) {
                        var data = [];
                        var layout = {
                            autosize:true,
                            title:obj['title'],
                            autoscale:true,
                            yaxis: {
                                title: {
                                    text:"duration in uSec"
                                }
                            }                
                        }
                        for(const index in obj['lines']) {
                            data.push({
                                x: obj['labels'],
                                y: obj['lines'][index]['data'],
                                type: 'scatter',
                                name: obj['lines'][index]['label']
                            })
                        }            
                        Plotly.newPlot(obj['id'], data, layout);            
                    }
                </script>
                <script id="exec1">
                </script>
            </body>
            
            </html>"###,
        )
    }
}
impl ReportBuilder for PlotlyReportBuilder {
    fn generate(&mut self, output: &str) {
        let html = get_template();
        let mut dom: Vec<Node> = parse(html.as_str()).unwrap();
        let mut graphs: BTreeMap<String, Graph> = BTreeMap::new();
        std::mem::swap(&mut self.graphs, &mut graphs);
        let mut qos_0_div: MultiMap<u32, Node> = MultiMap::new();
        let mut qos_1_div: MultiMap<u32, Node> = MultiMap::new();
        let mut qos_2_div: MultiMap<u32, Node> = MultiMap::new();
        for (id, graph) in graphs {
            let Graph {
                name,
                x_values,
                y_values,
                qos,
                data_len,
            } = graph;
            println!("-{}-{}-", name, id);
            let id = id.replace(' ', "_");
            let div: Node = Node::new_element("div", vec![("id", id.as_str())], vec![]);
            let lines_str =
                y_values
                    .into_iter()
                    .fold(String::new(), |mut str, Line { name, values }| {
                        str.push_str(&format!("{{\"label\":'{}',\"data\":{:?}}},", name, values));
                        str
                    });
            let script = format!(
                r#"drawPlotly({{"id":{:?},"title":{:?},"labels": {:?},"lines":[{}]}});"#,
                id, name, x_values, lines_str
            )
            .replace(' ', "");
            match qos {
                0 => {
                    qos_0_div.insert(data_len, div);
                }
                1 => {
                    qos_1_div.insert(data_len, div);
                }
                2 => {
                    qos_2_div.insert(data_len, div);
                }
                _ => {}
            }
            dom.insert_to(&Selector::from("#exec0"), Node::Text(script));
        }
        #[allow(clippy::map_clone)]
        for key in qos_0_div.keys().sorted().map(|it| *it).collect_vec() {
            for div in qos_0_div.remove(&key).unwrap() {
                dom.insert_to(&Selector::from("#qos_0_canvas"), div);
            }
        }
        #[allow(clippy::map_clone)]
        for key in qos_1_div.keys().sorted().map(|it| *it).collect_vec() {
            for div in qos_1_div.remove(&key).unwrap() {
                dom.insert_to(&Selector::from("#qos_1_canvas"), div);
            }
        }
        #[allow(clippy::map_clone)]
        for key in qos_2_div.keys().sorted().map(|it| *it).collect_vec() {
            for div in qos_2_div.remove(&key).unwrap() {
                dom.insert_to(&Selector::from("#qos_2_canvas"), div);
            }
        }
        self.write_to_file(output, &dom.trim().html());
    }
    fn get_graph(&mut self, name: String, qos: u32, data_len: u32) -> &mut Graph {
        let name = name + " qos " + &qos.to_string();
        if !self.graphs.contains_key(&name) {
            self.graphs.insert(
                name.to_string(),
                Graph {
                    name: name.to_string(),
                    x_values: Vec::new(),
                    y_values: Vec::new(),
                    qos,
                    data_len,
                },
            );
        }
        self.graphs.get_mut(&name).unwrap()
    }
}
pub fn build() -> impl ReportBuilder {
    PlotlyReportBuilder {
        graphs: BTreeMap::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_graph() {
        let mut r_builder = build();
        println!("hello");
        let graph1 = r_builder.get_graph(String::from("data_test"), 0, 32);
        graph1.add_point(&String::from("l1"), &String::from("a"), 10.0);
        graph1.add_point(&String::from("l1"), &String::from("b"), 20.0);
        graph1.add_point(&String::from("l1"), &String::from("c"), 10.0);
        graph1.add_point(&String::from("l2"), &String::from("a"), 20.0);
        graph1.add_point(&String::from("l2"), &String::from("b"), 30.0);
        graph1.add_point(&String::from("l2"), &String::from("c"), 20.0);

        // let graph2 = r_builder.get_graph(String::from("data_test2"), 0,32);
        // graph2.add_point(&String::from("l1"), &String::from("a"), 10.0);
        // graph2.add_point(&String::from("l1"), &String::from("b"), 20.0);
        // graph2.add_point(&String::from("l1"), &String::from("c"), 10.0);
        // graph2.add_point(&String::from("l2"), &String::from("a"), 20.0);
        // graph2.add_point(&String::from("l2"), &String::from("b"), 30.0);
        // graph2.add_point(&String::from("l2"), &String::from("c"), 20.0);

        let graph1 = r_builder.get_graph(String::from("data_test1"), 1, 32);
        graph1.add_point(&String::from("l1"), &String::from("a"), 10.0);
        graph1.add_point(&String::from("l1"), &String::from("b"), 20.0);
        graph1.add_point(&String::from("l1"), &String::from("c"), 10.0);
        graph1.add_point(&String::from("l2"), &String::from("a"), 20.0);
        graph1.add_point(&String::from("l2"), &String::from("b"), 30.0);
        graph1.add_point(&String::from("l2"), &String::from("c"), 20.0);

        // let graph2 = r_builder.get_graph(String::from("data_test2"), 2,32);
        // graph2.add_point(&String::from("l1"), &String::from("a"), 10.0);
        // graph2.add_point(&String::from("l1"), &String::from("b"), 20.0);
        // graph2.add_point(&String::from("l1"), &String::from("c"), 10.0);
        // graph2.add_point(&String::from("l2"), &String::from("a"), 20.0);
        // graph2.add_point(&String::from("l2"), &String::from("b"), 30.0);
        // graph2.add_point(&String::from("l2"), &String::from("c"), 20.0);

        r_builder.generate("public/a.html");
    }
}
