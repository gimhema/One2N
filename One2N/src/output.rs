use crate::setting::*;
use std::{collections::HashMap, path::PathBuf};

pub struct OutputText
{
    id : i64,
    text : String
}

impl OutputText
{
    pub fn new(_id : i64, _text : String) -> OutputText {
        return Self {
            id : _id,
            text : _text
        }
    }

    pub fn get_text(&self) -> &str {
        return &self.text
    }
}

pub struct OutputTextBundle
{
    lang : Language,
    text_contaier : Vec<OutputText>
}

impl OutputTextBundle
{
    pub fn new() -> Self {
        return Self {
            lang : Language::Default,
            text_contaier : Vec::new()
        }
    }

    pub fn set_lang(&mut self, _lang : Language) {
        self.lang = _lang
    }

    pub fn add_new_out_text(&mut self, _text : OutputText) {
        self.text_contaier.push(_text);
    }
}

pub struct NOutput
{
    generate_path : PathBuf,
    n_out_text_bundles : HashMap<Language, OutputTextBundle>
}

impl NOutput {

    pub fn new() -> Self {

        return Self{
            generate_path : PathBuf::new(),
            n_out_text_bundles : HashMap::new()
        }

    }

    pub fn write_text()
    {
        
    }
    
}