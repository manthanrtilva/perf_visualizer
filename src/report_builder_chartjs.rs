use html_editor::operation::*;
use html_editor::{parse, Node};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::prelude::*;
use std::io::BufReader;
use std::io::Write;
use crate::report_builder::ReportBuilder;
use crate::report_builder::Graph;
use crate::report_builder::Line;

pub struct ChartJSReportBuilder {
    graphs: BTreeMap<String, Graph>,
}

fn get_template() -> String {
    if true {
        let file = File::open("template/report_chartjs.html").unwrap();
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
                <link href="https://cdn.jsdelivr.net/npm/bootstrap@5.0.2/dist/css/bootstrap.min.css" rel="stylesheet" integrity="sha384-EVSTQN3/azprG1Anm3QDgpJLIm9Nao0Yz1ztcQTwFspd3yD65VohhpuuCOmLASjC" crossorigin="anonymous">
            </head>
            
            <body>
                <div class="accordion" id="reportMain">
                    <div class="accordion-item">
                        <h2 class="accordion-header" id="qos_0">
                            <button class="accordion-button" type="button" data-bs-toggle="collapse" data-bs-target="#collapseOne" aria-expanded="true" aria-controls="collapseOne">
                                QoS 0 Test Result
                            </button>
                        </h2>
                        <div id="collapseOne" class="accordion-collapse collapse show" aria-labelledby="qos_0" data-bs-parent="#reportMain">
                            <div class="accordion-body" id="qos_0_canvas">
                            </div>
                        </div>
                    </div>
                    <div class="accordion-item">
                        <h2 class="accordion-header" id="qos_1">
                            <button class="accordion-button collapsed" type="button" data-bs-toggle="collapse" data-bs-target="#collapseTwo" aria-expanded="false" aria-controls="collapseTwo">
                                QoS 1 Test Result
                            </button>
                        </h2>
                        <div id="collapseTwo" class="accordion-collapse collapse" aria-labelledby="qos_1" data-bs-parent="#reportMain">
                            <div class="accordion-body" id="qos_1_canvas">
                            </div>
                        </div>
                    </div>
                    <div class="accordion-item">
                        <h2 class="accordion-header" id="qos_2">
                            <button class="accordion-button collapsed" type="button" data-bs-toggle="collapse" data-bs-target="#collapseThree" aria-expanded="false" aria-controls="collapseThree">
                                QoS 2 Test Result
                            </button>
                        </h2>
                        <div id="collapseThree" class="accordion-collapse collapse" aria-labelledby="qos_2" data-bs-parent="#reportMain">
                            <div class="accordion-body" id="qos_2_canvas">
                            </div>
                        </div>
                    </div>
                </div>
                <script src="https://cdn.jsdelivr.net/npm/bootstrap@5.0.2/dist/js/bootstrap.bundle.min.js" integrity="sha384-MrcW6ZMFYlzcLA8Nl+NtUVF0sA7MsXsP1UyJoMp4YLEuNSfAP+JcXn/tWtIaxVXM" crossorigin="anonymous"></script>
                <script src="https://cdnjs.cloudflare.com/ajax/libs/Chart.js/2.7.2/Chart.js"></script>
                <script id="exec0">
                function getRandomColor() { //generates random colour
                    var letters = '0123456789ABCDEF'.split('');
                    var color = '#';
                    for (var x = 0; x < 6; x++) {
                        color += letters[Math.floor(Math.random() * 16)];
                    }
                    return color;
                }
                var graphs = {}
                </script>
                <script id="exec1">
                for (const key in graphs) {
                    var datasets = [];
                    for (const index in graphs[key]["lines"]) {
                        datasets.push({
                            label: graphs[key]["lines"][index]['label'],
                            data: graphs[key]["lines"][index]['data'],
                            borderColor: getRandomColor(),
                            lineTension: 0,
                            fill: false,
                        })
                    }
                    new Chart(document.getElementById(key).getContext('2d'), {
                        type: 'line',
                        data: {
                            labels: graphs[key]["lables"],
                            datasets: datasets
                        },
                        options: {
                            responsive: true,
                            plugins: {
                                legend: {
                                    position: 'top',
                                },
                                title: {
                                    display: true,
                                    text: 'Chart.js Line Chart'
                                }
                            }
                        },
                    });
                }
                </script>
            </body>
            
            </html>"###,
        )
    }
}
impl ReportBuilder for ChartJSReportBuilder{
    fn generate(&mut self, output: &str) {
        let html = get_template();
        let mut dom: Vec<Node> = parse(html.as_str()).unwrap();
        let mut graphs: BTreeMap<String, Graph> = BTreeMap::new();
        std::mem::swap(&mut self.graphs, &mut graphs);
        for (id, graph) in graphs {
            let Graph {
                name,
                x_values,
                y_values,
                qos,
                data_len: _,
            } = graph;
            println!("-{}-", name);
            let h1: Node = Node::new_element("h1", vec![], vec![Node::Text(name.to_string())]);
            let id = id.replace(' ', "_");
            let canvas: Node = Node::new_element("canvas", vec![("id", id.as_str())], vec![]);
            let lines_str =
                y_values
                    .into_iter()
                    .fold(String::new(), |mut str, Line { name, values }| {
                        str.push_str(&format!("{{\"label\":'{}',\"data\":{:?}}},", name, values));
                        str
                    });
            let script = format!(r#"graphs['{}']={{"name":{:?},"lables": {:?},"lines":[{}]}};"#,id, name, x_values, lines_str).replace(' ', "");
            let div: Node = Node::new_element("div", vec![], vec![h1, canvas]);
            match qos {
                0 => {
                    dom.insert_to(&Selector::from("#qos_0_canvas"), div);
                }
                1 => {
                    dom.insert_to(&Selector::from("#qos_1_canvas"), div);
                }
                2 => {
                    dom.insert_to(&Selector::from("#qos_2_canvas"), div);
                }
                _ => {}
            }
            dom.insert_to(&Selector::from("#exec0"), Node::Text(script));
        }
        let html = dom.trim().html();
        let mut output = File::create(output).unwrap();
        let _ = write!(output, "{}", html);
    }
    fn get_graph(&mut self, name: String, qos: u32,data_len:u32 ) -> &mut Graph {
        let tname = name.to_string()+" qos "+&qos.to_string();
        if !self.graphs.contains_key(&tname) {
            self.graphs.insert(tname.to_string(),Graph { name, x_values: Vec::new(), y_values: Vec::new(), qos ,data_len});
        }
        self.graphs.get_mut(&tname).unwrap()
    }
}
#[allow(dead_code)]
pub fn build() -> impl ReportBuilder {
    ChartJSReportBuilder { graphs: BTreeMap::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_graph() {
        let mut r_builder = build();
        println!("hello");
        let graph1 = r_builder.get_graph(String::from("data_test"), 0,32);
        graph1.add_point(&String::from("l1"), &String::from("a"), 10.0);
        graph1.add_point(&String::from("l1"), &String::from("b"), 20.0);
        graph1.add_point(&String::from("l1"), &String::from("c"), 10.0);
        graph1.add_point(&String::from("l2"), &String::from("a"), 20.0);
        graph1.add_point(&String::from("l2"), &String::from("b"), 30.0);
        graph1.add_point(&String::from("l2"), &String::from("c"), 20.0);

        let graph2 = r_builder.get_graph(String::from("data_test2"), 0,32);
        graph2.add_point(&String::from("l1"), &String::from("a"), 10.0);
        graph2.add_point(&String::from("l1"), &String::from("b"), 20.0);
        graph2.add_point(&String::from("l1"), &String::from("c"), 10.0);
        graph2.add_point(&String::from("l2"), &String::from("a"), 20.0);
        graph2.add_point(&String::from("l2"), &String::from("b"), 30.0);
        graph2.add_point(&String::from("l2"), &String::from("c"), 20.0);

        let graph1 = r_builder.get_graph(String::from("data_test"), 1,32);
        graph1.add_point(&String::from("l1"), &String::from("a"), 10.0);
        graph1.add_point(&String::from("l1"), &String::from("b"), 20.0);
        graph1.add_point(&String::from("l1"), &String::from("c"), 10.0);
        graph1.add_point(&String::from("l2"), &String::from("a"), 20.0);
        graph1.add_point(&String::from("l2"), &String::from("b"), 30.0);
        graph1.add_point(&String::from("l2"), &String::from("c"), 20.0);

        let graph2 = r_builder.get_graph(String::from("data_test2"), 2,32);
        graph2.add_point(&String::from("l1"), &String::from("a"), 10.0);
        graph2.add_point(&String::from("l1"), &String::from("b"), 20.0);
        graph2.add_point(&String::from("l1"), &String::from("c"), 10.0);
        graph2.add_point(&String::from("l2"), &String::from("a"), 20.0);
        graph2.add_point(&String::from("l2"), &String::from("b"), 30.0);
        graph2.add_point(&String::from("l2"), &String::from("c"), 20.0);

        r_builder.generate("public/a.html");
    }
}
