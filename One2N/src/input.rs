use crate::tsv_parser::*;


pub struct TargetText
{
    text : String
}

impl TargetText {
    
    pub fn new() -> Self {
        return Self {
            text : "".to_string()
        }
    }

    pub fn get_text(&self) -> String {
        return self.text.clone()
    }

}

pub struct OneInput
{
    input_path : String,
    text_container : Vec<TargetText>
}

impl OneInput {

    pub fn new() -> Self {

        return Self{
            input_path : "".to_string(),
            text_container : Vec::new()
        }

    }
    
    pub fn read_input(&mut self)
    {
        // 지정된 input_path로부터 타겟된 번역 문장 리스트들을 쭉 읽는다.

        loop {
            // 파일 io

            // 여기에 행 바이 행으로 읽어들인 텍스트들을
            // let new_text = "".to_string();

            // self.add_new_text(new_text);

            
        }
    }

    pub fn add_new_text(&mut self, new_text : TargetText)
    {
        self.text_container.push(new_text);
    }

}