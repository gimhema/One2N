
use crate::input::*;
use crate::output::*;
use crate::setting::*;
use crate::agent::*;

pub struct TransPipline
{
    setting_manager : SettingManager,
    input_module : OneInput,
    output_module : NOutput,
    model_agent : ModelAgent
}

impl TransPipline
{
    pub fn new() -> Self {
        Self {
            setting_manager: SettingManager::new(),
            input_module: OneInput::new(),
            output_module: NOutput::new(),
            model_agent : ModelAgent::new()
        }
    }

    pub fn init(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("Start Setup");

        // 세팅정보 읽기
        println!("Read Setting Info . . . .");
        self.setting_manager.read_ini(DEFAULT_SETTING_PATH)?;
        println!(
            "  model : {:?} ({})\n  input : {}\n  output: {}",
            self.setting_manager.model_load_opt(),
            self.setting_manager.model_path(),
            self.setting_manager.input_lang().code(),
            self.setting_manager
                .output_lang_sorted()
                .iter()
                .map(|l| l.code())
                .collect::<Vec<_>>()
                .join(", ")
        );

        self.model_agent.init(
            self.setting_manager.model_path().to_string(),
            self.setting_manager.model_load_opt(),
        );

        // 모델 로딩
        self.model_agent.load_model()?;
        Ok(())
    }

    pub fn go(&mut self) -> Result<(), Box<dyn std::error::Error>> {

        // 등록된 입력 리스트 입력 모듈로 전달
        println!("Input Step . . . .");
        let count = self.input_module.read_input()?;
        println!("  {count} text(s) from {DEFAULT_INPUT_PATH}");
        if count == 0 {
            println!("Nothing to translate.");
            return Ok(());
        }

        // 입력모듈의 문장들을 모델 에이전트에게 언어별로 추론 및 생성 지시
        println!("Translate Step . . . .");
        let source = self.setting_manager.input_lang();
        let targets = self.setting_manager.output_lang_sorted();
        let mut failed = 0usize;

        for target in targets {
            for (i, text) in self.input_module.texts().iter().enumerate() {
                print!("  [{}] {}/{} (id={}) ", target.code(), i + 1, count, text.get_id());

                match self.model_agent.generate(text.get_text(), source, target) {
                    Ok(translated) => {
                        println!("ok");
                        self.output_module.add_out_text(target, OutputText::new(text.get_id(), translated));
                    }
                    // 한 문장이 실패해도 나머지 번역은 계속 진행 (실패한 id는 출력 파일에서 빠짐)
                    Err(e) => {
                        println!("failed: {e}");
                        failed += 1;
                    }
                }
            }
        }

        // 에이전트가 생성한 출력값을 언어별 파일로 저장
        println!("Output Step . . . .");
        for path in self.output_module.write_text()? {
            println!("  {}", path.display());
        }

        if failed > 0 {
            println!("Generate Completed with {failed} failure(s).");
        } else {
            println!("Generate Completed.");
        }
        Ok(())
    }
}
