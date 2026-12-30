#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuspectEngine {
    Classic,
    Native,
}

impl SuspectEngine {
    pub fn parse(raw: &str, gpu: &str) -> Self {
        let g = gpu.to_ascii_lowercase();
        let is_nvidia = g.contains("rtx") || g.contains("gtx") || g.contains("nvidia");
        if raw.eq_ignore_ascii_case("classic") && is_nvidia {
            SuspectEngine::Classic
        } else {
            SuspectEngine::Native
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SuspectEngine::Classic => "Suspect Classic",
            SuspectEngine::Native => "Suspect Native",
        }
    }
}
