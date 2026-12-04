use std::path::{Path, PathBuf};

use crate::tsv_parser::*;

/// 번역 대상 문장 리스트 기본 경로
pub const DEFAULT_INPUT_PATH: &str = "data/input/target_text.tsv";

/// 입력 TSV의 컬럼 이름 (id: 정수 식별자, source: 원문)
///
/// 입력 파일 포맷 (헤더와 id/source 컬럼 필수, 그 외 컬럼은 무시)
/// ```text
/// id	source
/// 1	안녕하세요
/// 2	반갑습니다
/// ```
pub const ID_COLUMN : &str = "id";
pub const SOURCE_COLUMN: &str = "source";


pub struct TargetText
{
    id : i64,
    text : String
}

impl TargetText {

    pub fn new(_id : i64, text : impl Into<String>) -> Self {
        return Self {
            id : _id,
            text : text.into()
        }
    }

    pub fn get_id(&self) -> i64 {
        return self.id
    }

    pub fn get_text(&self) -> &str {
        return &self.text
    }

}

pub struct OneInput
{
    input_path : PathBuf,
    text_container : Vec<TargetText>
}

impl OneInput {

    pub fn new() -> Self {

        return Self{
            input_path : PathBuf::from(DEFAULT_INPUT_PATH),
            text_container : Vec::new()
        }

    }

    pub fn set_input_path<P: AsRef<Path>>(&mut self, path : P)
    {
        self.input_path = path.as_ref().to_path_buf();
    }

    pub fn texts(&self) -> &[TargetText]
    {
        return &self.text_container
    }

    /// 지정된 input_path로부터 타겟된 번역 문장 리스트들을 읽어 text_container에 추가한다.
    /// 원문이 비어있는(공백뿐인) 행은 건너뛴다. 추가된 문장 수를 반환.
    pub fn read_input(&mut self) -> TsvResult<usize>
    {
        let table = TsvParser::new().read_file(&self.input_path)?;

        // 완전히 빈 파일이면 읽을 문장이 없음
        if table.headers().is_none() {
            return Ok(0);
        }

        let id_idx = table
            .column_index(ID_COLUMN)
            .ok_or_else(|| TsvError::MissingColumn(ID_COLUMN.to_string()))?;
        let source_idx = table
            .column_index(SOURCE_COLUMN)
            .ok_or_else(|| TsvError::MissingColumn(SOURCE_COLUMN.to_string()))?;

        let before = self.text_container.len();

        for mut row in table.into_rows() {
            // row를 소비하지 않고 원문 칸만 꺼내옴
            let text = std::mem::take(&mut row[source_idx]);
            if text.trim().is_empty() {
                continue;
            }

            let id: i64 = row[id_idx].trim().parse().map_err(|_| TsvError::InvalidValue {
                column: ID_COLUMN.to_string(),
                value: row[id_idx].clone(),
            })?;

            self.add_new_text(TargetText::new(id, text));
        }

        return Ok(self.text_container.len() - before)
    }

    pub fn add_new_text(&mut self, new_text : TargetText)
    {
        self.text_container.push(new_text);
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn read_from(name: &str, body: &str) -> (OneInput, TsvResult<usize>) {
        let dir = std::env::temp_dir().join(format!("one2n_input_test_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        fs::write(&path, body).unwrap();

        let mut input = OneInput::new();
        input.set_input_path(&path);
        let result = input.read_input();
        fs::remove_file(&path).unwrap();
        (input, result)
    }

    #[test]
    fn reads_source_column() {
        let (input, r) = read_from("ok.tsv", "id\tsource\n1\t안녕하세요\n2\t\n3\t반갑습니다\\n또 만나요\n");
        assert_eq!(r.unwrap(), 2);
        let texts: Vec<(i64, &str)> =
            input.texts().iter().map(|t| (t.get_id(), t.get_text())).collect();
        assert_eq!(texts, [(1, "안녕하세요"), (3, "반갑습니다\n또 만나요")]);
    }

    #[test]
    fn missing_id_column_is_error() {
        let (_, r) = read_from("no_id.tsv", "source\nhello\n");
        assert!(matches!(r, Err(TsvError::MissingColumn(c)) if c == ID_COLUMN));
    }

    #[test]
    fn non_numeric_id_is_error() {
        let (_, r) = read_from("bad_id.tsv", "id\tsource\nabc\thello\n");
        assert!(matches!(r, Err(TsvError::InvalidValue { column, value })
            if column == ID_COLUMN && value == "abc"));
    }

    #[test]
    fn empty_file_reads_nothing() {
        let (input, r) = read_from("empty.tsv", "");
        assert_eq!(r.unwrap(), 0);
        assert!(input.texts().is_empty());
    }

    #[test]
    fn missing_source_column_is_error() {
        let (_, r) = read_from("bad.tsv", "id\ttext\n1\thello\n");
        assert!(matches!(r, Err(TsvError::MissingColumn(c)) if c == SOURCE_COLUMN));
    }
}
