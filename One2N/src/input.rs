use crate::tsv_parser::*;

pub struct InputSchema
{
    text : String
}


pub struct OneInput
{
    input_path : String
    text_container : Vec<InputSchema>
}

impl OneInput {

    pub fn new() -> Self {

        return Self{
            input_path : "".to_string(),
            text_container : Vec::new()
        }

    }
    
    pub fn read_input()
    {
        
    }

}