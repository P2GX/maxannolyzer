use super::maxo_annotation::MaxoAnnotation;




pub struct MaxoAnnotationContainer {
    annotations: Vec<MaxoAnnotation>,
}


impl MaxoAnnotationContainer {

    pub fn new(lines: Vec<String>) -> Self {
        Self { annotations: vec![] }
    }
    
}