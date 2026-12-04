use crate::setting::*;

pub struct OutputText
{
    lang : Language,
    id : i64,
    text : String
}

impl OutputText
{
    pub fn new(_lang : Language, _id : i64, _text : String) -> OutputText {
        return Self {
            lang : _lang,
            id : _id,
            text : _text
        }
    }

    pub fn get_text(&self) -> &str {
        return &self.text
    }
}

pub struct NOutput
{
    generate_path : String
}

impl NOutput {

    pub fn new() -> Self {

        return Self{generate_path : "".to_string()}

    }

    pub fn write_text()
    {
        
    }
    
}