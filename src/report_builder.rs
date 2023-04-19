use html_editor::operation::*;
use html_editor::{parse, Node};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::prelude::*;
use std::io::BufReader;
use std::io::Write;

#[derive(Debug)]
struct Graph {
    x_values: Vec<String>,
    avg_rtt: Vec<f64>,
    avg_real_rtt: Vec<f64>,
    avg_sent_diff: Vec<f64>,
    qos: u32,
}
impl Graph {
    pub fn add_point(
        &mut self,
        x_label: String,
        avg_rtt: f64,
        avg_real_rtt: f64,
        avg_sent_diff: f64,
    ) {
        self.x_values.push(x_label);
        self.avg_rtt.push(avg_rtt);
        self.avg_real_rtt.push(avg_real_rtt);
        self.avg_sent_diff.push(avg_sent_diff);
    }
}
#[derive(Debug)]
pub struct ReportBuilder {
    graphs: BTreeMap<String, Graph>,
}

impl ReportBuilder {
    pub fn generate(&self, output: &String) {
        let file = File::open("template/report1.html").unwrap();
        let mut buf_reader = BufReader::new(file);
        let mut html = String::new();
        buf_reader.read_to_string(&mut html).unwrap();
        let mut dom = parse(html.as_str()).unwrap();
        for (name, graph) in &self.graphs {
            // let x_labels = &graph
            //     .iter()
            //     .map(|(_, v)| v.x_values.clone())
            //     .take(1)
            //     .collect::<Vec<_>>()[0];
            let h1: Node = Node::new_element("h1", vec![], vec![Node::Text(name.to_string())]);
            let id = name.replace(" ", "_");
            let canvas: Node = Node::new_element("canvas", vec![("id", id.as_str())], vec![]);
            let script = format!(
                r#"      var {} = new Chart(document.getElementById("{}").getContext('2d'), {{
        type: 'line',
        data: {{
          labels: {:?},
          datasets: [
            {{
              label: 'avg_rtt',
              data: {:?},
              borderColor : getRandomColor(),
              lineTension: 0,
              fill: false,
            }},
            {{
              label: 'avg_real_rtt',
              data: {:?},
              borderColor : getRandomColor(),
              lineTension: 0,
              fill: false,
            }},
            {{
              label: 'avg_sent_diff',
              data: {:?},
              borderColor : getRandomColor(),
              lineTension: 0,
              fill: false,
            }}
          ]
        }},
        options: {{
          responsive: true,
          plugins: {{
            legend: {{
              position: 'top',
            }},
            title: {{
              display: true,
              text: 'Chart.js Line Chart'
            }}
          }}
        }},
      }});
"#,
                id, id, graph.x_values, graph.avg_rtt, graph.avg_real_rtt, graph.avg_sent_diff
            );
            // println!("{:?} {:?}", id, graph.qos);
            let div: Node = Node::new_element("div", vec![], vec![h1, canvas]);
            match graph.qos {
                0 => {
                    dom.insert_to(&Selector::from("#exec"), Node::Text(script));
                    dom.insert_to(&Selector::from("#qos_0_canvas"), div);
                }
                1 => {
                    dom.insert_to(&Selector::from("#exec"), Node::Text(script));
                    dom.insert_to(&Selector::from("#qos_1_canvas"), div);
                }
                2 => {
                    dom.insert_to(&Selector::from("#exec"), Node::Text(script));
                    dom.insert_to(&Selector::from("#qos_2_canvas"), div);
                }
                _ => {
                    // dom.insert_to(&Selector::from("body"), div);
                }
            }
        }
        let html = dom.trim().html();
        let mut output = File::create(output).unwrap();
        let _ = write!(output, "{}", html);
    }
    pub fn add_point(
        &mut self,
        name: String,
        x_label: String,
        avg_rtt: f64,
        avg_real_rtt: f64,
        avg_sent_diff: f64,
        qos: u32,
    ) {
        let graph = self.get_graph(&name, qos);
        graph.add_point(x_label, avg_rtt, avg_real_rtt, avg_sent_diff)
    }
    fn get_graph(&mut self, name: &String, qos: u32) -> &mut Graph {
        if !self.graphs.contains_key(name) {
            self.graphs.insert(
                name.to_string(),
                Graph {
                    x_values: Vec::new(),
                    avg_rtt: Vec::new(),
                    avg_real_rtt: Vec::new(),
                    avg_sent_diff: Vec::new(),
                    qos,
                },
            );
        }
        self.graphs.get_mut(name).unwrap()
    }
}
pub fn build() -> ReportBuilder {
    ReportBuilder {
        graphs: BTreeMap::new(),
    }
}
