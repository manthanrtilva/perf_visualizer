use std::fs::File;
use std::io::Write;

pub struct Line {
    pub name: String,
    pub values: Vec<f64>,
}
impl Line {
    pub fn add_point_at(&mut self, index: usize, value: f64) {
        self.values.insert(index, value);
    }
    pub fn append_point(&mut self, value: f64) {
        self.values.push(value);
    }
}
pub struct Graph {
    pub name: String,
    pub x_values: Vec<String>,
    pub y_values: Vec<Line>,
    pub qos: u32,
    pub data_len: u32,
}
impl Graph {
    pub fn add_point(&mut self, line_name: &String, x_label: &String, y_label: f64) {
        let found = self
            .x_values
            .iter()
            .enumerate()
            .find(|(_, name)| *name == x_label);
        if let Some((found_index, _)) = found {
            let line = self
                .y_values
                .iter_mut()
                .find(|line| &line.name == line_name);
            if let Some(line) = line {
                line.add_point_at(found_index, y_label)
            } else {
                let mut line = Line {
                    name: line_name.to_string(),
                    values: Vec::new(),
                };
                line.add_point_at(found_index, y_label);
                self.y_values.push(line);
            }
        } else {
            self.x_values.push(x_label.to_string());
            let line = self
                .y_values
                .iter_mut()
                .find(|line| &line.name == line_name);
            if let Some(line) = line {
                line.append_point(y_label)
            } else {
                let mut line = Line {
                    name: line_name.to_string(),
                    values: Vec::new(),
                };
                line.append_point(y_label);
                self.y_values.push(line);
            }
        }
    }
    // }
}
pub trait ReportBuilder {
    fn generate(&mut self,path:&str);
    fn get_graph(&mut self, name: String, qos: u32, data_len:u32) -> &mut Graph;
    fn write_to_file(&self, path: &str, data: &String) {
        // let html = dom.trim().html();
        let mut output = File::create(path).unwrap_or_else(|err| panic!("Unable to create file : {} {:?}",path,err));
        let _ = write!(output, "{}", data);
    }
}
