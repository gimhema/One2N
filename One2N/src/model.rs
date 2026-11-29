use crate::llm_interface::{GenerationParams, LlmError, LlmInterface, LlmResult};
use crate::prompt::PromptDocs;
use crate::setting::Language;

/// LLM 백엔드를 감싸고 번역 프롬프트를 구성해 추론을 수행한다.
pub struct Model
{
    prompt_docs : PromptDocs,
    params : GenerationParams,
    backend : Option<Box<dyn LlmInterface>>
}

impl Model
{
    pub fn new() -> Self
    {
        return Self {
            prompt_docs : PromptDocs::new(),
            params : GenerationParams::default(),
            backend : None
        }
    }

    /// 사용할 LLM 백엔드를 지정 (기존 백엔드는 교체됨)
    pub fn set_backend(&mut self, backend : Box<dyn LlmInterface>)
    {
        self.backend = Some(backend);
    }

    /// 프롬프트 관리 객체 (템플릿/추가 지시문 수정용)
    #[allow(dead_code)]
    pub fn prompt_docs_mut(&mut self) -> &mut PromptDocs
    {
        &mut self.prompt_docs
    }

    #[allow(dead_code)]
    pub fn set_params(&mut self, params : GenerationParams)
    {
        self.params = params;
    }

    /// 백엔드 모델 준비 (가중치 로딩 / 서버 연결 확인)
    pub fn load(&mut self) -> LlmResult<()>
    {
        let backend = self.backend.as_mut().ok_or(LlmError::NotLoaded)?;
        println!("  backend : {}", backend.name());
        backend.load()
    }

    pub fn is_loaded(&self) -> bool
    {
        self.backend.as_ref().is_some_and(|b| b.is_loaded())
    }

    /// `text`(source 언어)를 target 언어로 번역한 결과를 반환한다.
    pub fn inference(&mut self, text : &str, source : Language, target : Language) -> LlmResult<String>
    {
        if text.trim().is_empty() {
            return Ok(String::new());
        }

        let system = self.prompt_docs.translation_system(source, target);
        let backend = self.backend.as_mut().ok_or(LlmError::NotLoaded)?;
        let output = backend.generate(Some(&system), text, &self.params)?;
        Ok(output.trim().to_string())
    }
}
