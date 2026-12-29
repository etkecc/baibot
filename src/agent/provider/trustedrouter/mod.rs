use super::openai_compat::Config;

pub fn default_config() -> Config {
    let mut config = Config {
        base_url: "https://api.trustedrouter.com/v1".to_owned(),

        text_to_speech: None,
        image_generation: None,
        speech_to_text: None,

        ..Default::default()
    };

    if let Some(ref mut config) = config.text_generation.as_mut() {
        config.model_id = "openai/gpt-oss-120b".to_owned();
        config.max_context_tokens = 131_072;
        config.max_response_tokens = Some(4096);
    }

    config
}
