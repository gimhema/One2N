// 프롬프트 관리
//
// 모델에 전달되는 프롬프트 문구를 한 곳에서 관리한다.
// 템플릿의 치환자: {source} = 원문 언어 이름, {target} = 번역 대상 언어 이름

use crate::setting::Language;

/// 기본 번역 시스템 프롬프트 템플릿
pub const DEFAULT_TRANSLATION_TEMPLATE: &str = "\
You are a professional translator. Translate the user's text from {source} into {target}.
Rules:
- Output only the translated text, with no explanations, notes, or quotes.
- Preserve the original meaning, tone, line breaks, and formatting.
- Keep placeholders, variables, tags, and code (e.g. {0}, %s, <b>, \\n) unchanged.
- Do not translate proper nouns that are normally left as-is.";

/// 원문 언어가 지정되지 않았을 때 {source} 자리에 들어갈 문구
pub const UNKNOWN_SOURCE_LANG: &str = "the source language";

pub struct PromptDocs
{
    /// 번역 시스템 프롬프트 템플릿
    translation_template : String,
    /// 템플릿 뒤에 덧붙일 추가 지시문 (용어집, 스타일 가이드 등)
    extra_instruction : String
}

impl PromptDocs
{
    pub fn new() -> Self
    {
        return Self {
            translation_template : DEFAULT_TRANSLATION_TEMPLATE.to_string(),
            extra_instruction : "".to_string()
        }
    }

    /// 번역 템플릿 교체 (빈 문자열이면 기본 템플릿으로 되돌림)
    #[allow(dead_code)]
    pub fn set_translation_template(&mut self, template : impl Into<String>)
    {
        let template = template.into();
        self.translation_template = if template.trim().is_empty() {
            DEFAULT_TRANSLATION_TEMPLATE.to_string()
        } else {
            template
        };
    }

    #[allow(dead_code)]
    pub fn set_extra_instruction(&mut self, instruction : impl Into<String>)
    {
        self.extra_instruction = instruction.into();
    }

    /// source -> target 번역용 시스템 프롬프트 생성
    pub fn translation_system(&self, source : Language, target : Language) -> String
    {
        let src = if source == Language::Default { UNKNOWN_SOURCE_LANG } else { source.name() };

        let mut prompt = self
            .translation_template
            .replace("{source}", src)
            .replace("{target}", target.name());

        let extra = self.extra_instruction.trim();
        if !extra.is_empty() {
            prompt.push_str("\n\n");
            prompt.push_str(extra);
        }
        prompt
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_translation_prompt() {
        let mut docs = PromptDocs::new();
        let p = docs.translation_system(Language::Korean, Language::English);
        assert!(p.contains("from Korean into English"));
        assert!(p.contains("{0}"), "placeholder example must stay literal");

        let p = docs.translation_system(Language::Default, Language::Japanese);
        assert!(p.contains(&format!("from {UNKNOWN_SOURCE_LANG} into Japanese")));

        docs.set_extra_instruction("Use formal tone.");
        assert!(docs.translation_system(Language::Korean, Language::English).ends_with("\n\nUse formal tone."));

        docs.set_translation_template("{source}->{target}");
        assert_eq!(docs.translation_system(Language::English, Language::Korean), "English->Korean\n\nUse formal tone.");
    }
}
