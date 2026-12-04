use crate::setting::*;
use crate::tsv_parser::*;
use std::{collections::HashMap, path::{Path, PathBuf}};

// 번역 완료 텍스트파일 경로: "{DEFAULT_OUTPUT_DIR}/{OUTPUT_FILE_STEM}_{언어코드}.tsv"
// 예) ja : "data/output/output_ja.tsv", en : "data/output/output_en.tsv" . . .
pub const DEFAULT_OUTPUT_DIR: &str = "data/output";
pub const OUTPUT_FILE_STEM: &str = "output";

// 출력 TSV 컬럼 이름
pub const OUT_ID_COLUMN: &str = "id";
pub const OUT_TEXT_COLUMN: &str = "translated";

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

    pub fn get_id(&self) -> i64 {
        return self.id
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

    pub fn get_lang(&self) -> Language {
        return self.lang
    }

    pub fn add_new_out_text(&mut self, _text : OutputText) {
        self.text_contaier.push(_text);
    }

    pub fn texts(&self) -> &[OutputText] {
        return &self.text_contaier
    }

    /// id 순으로 정렬된 TSV 테이블로 변환
    fn to_table(&self) -> TsvResult<TsvTable> {
        let mut sorted: Vec<&OutputText> = self.text_contaier.iter().collect();
        sorted.sort_by_key(|t| t.id);

        let mut table = TsvTable::new(vec![OUT_ID_COLUMN, OUT_TEXT_COLUMN])?;
        for t in sorted {
            table.push_row(vec![t.id.to_string(), t.text.clone()])?;
        }
        return Ok(table)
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
            generate_path : PathBuf::from(DEFAULT_OUTPUT_DIR),
            n_out_text_bundles : HashMap::new()
        }

    }

    pub fn set_generate_path<P: AsRef<Path>>(&mut self, path : P) {
        self.generate_path = path.as_ref().to_path_buf();
    }

    /// 언어별 번들에 번역 결과 추가. 해당 언어 번들이 없으면 새로 만든다.
    pub fn add_out_text(&mut self, lang : Language, text : OutputText) {
        self.n_out_text_bundles
            .entry(lang)
            .or_insert_with(|| {
                let mut bundle = OutputTextBundle::new();
                bundle.set_lang(lang);
                bundle
            })
            .add_new_out_text(text);
    }

    pub fn bundle(&self, lang : Language) -> Option<&OutputTextBundle> {
        return self.n_out_text_bundles.get(&lang)
    }

    /// 언어별 번들을 각각 "{generate_path}/output_{언어코드}.tsv"로 저장한다.
    /// 디렉터리가 없으면 생성하고, 같은 이름의 파일은 덮어쓴다.
    /// 저장한 파일 경로들을 언어 코드 순으로 반환.
    pub fn write_text(&self) -> TsvResult<Vec<PathBuf>>
    {
        let mut bundles: Vec<&OutputTextBundle> = self.n_out_text_bundles.values().collect();
        bundles.sort_by_key(|b| b.lang.code());

        let parser = TsvParser::new();
        let mut written = Vec::with_capacity(bundles.len());

        for bundle in bundles {
            let path = lang_file_path(&self.generate_path, OUTPUT_FILE_STEM, bundle.lang.code());
            parser.write_file(&path, &bundle.to_table()?)?;
            written.push(path);
        }

        return Ok(written)
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn writes_one_file_per_language() {
        let dir = std::env::temp_dir().join(format!("one2n_output_test_{}", std::process::id()));

        let mut out = NOutput::new();
        out.set_generate_path(&dir);
        // 일부러 id 역순으로 추가 -> 파일에는 id 순으로 저장되어야 함
        out.add_out_text(Language::Japanese, OutputText::new(2, "またね\n元気で".to_string()));
        out.add_out_text(Language::Japanese, OutputText::new(1, "こんにちは".to_string()));
        out.add_out_text(Language::English, OutputText::new(1, "Hello".to_string()));

        let written = out.write_text().unwrap();
        assert_eq!(written, [dir.join("output_en.tsv"), dir.join("output_ja.tsv")]);

        let ja = fs::read_to_string(dir.join("output_ja.tsv")).unwrap();
        assert_eq!(ja, "id\ttranslated\n1\tこんにちは\n2\tまたね\\n元気で\n");

        let en = TsvParser::new().read_file(dir.join("output_en.tsv")).unwrap();
        assert_eq!(en.get(0, OUT_TEXT_COLUMN), Some("Hello"));

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn no_bundles_writes_nothing() {
        let out = NOutput::new();
        assert!(out.write_text().unwrap().is_empty());
    }
}
