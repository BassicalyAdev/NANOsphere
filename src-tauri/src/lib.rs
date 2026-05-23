use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

// ── Profiles ──────────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Profile {
    Eco,
    Turbo,
    Absolute,
    Matrix,
}

impl Profile {
    pub fn label(&self) -> &str {
        match self {
            Self::Eco => "ECO",
            Self::Turbo => "TURBO",
            Self::Absolute => "ABSOLUTE",
            Self::Matrix => "MATRIX",
        }
    }
    pub fn color(&self) -> &str {
        match self {
            Self::Eco => "#00ff88",
            Self::Turbo => "#00d4ff",
            Self::Absolute => "#ff3366",
            Self::Matrix => "#aa66ff",
        }
    }
    pub fn description(&self) -> &str {
        match self {
            Self::Eco => "Low power · 1024 ctx · q4_0 cache · Brief utility",
            Self::Turbo => "Performance · 4096 ctx · FlashAttention · Deep analysis",
            Self::Absolute => "Chaos · Temp 1.35 · Unfiltered · Raw cynicism",
            Self::Matrix => "Dev mode · OS arch · Hardware prototyping · Clean code",
        }
    }
}

// ── Modes ─────────────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Mode {
    Chat,
    Talk,
}

// ── Session State ─────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStats {
    pub messages: u32,
    pub tokens_generated: u32,
    pub start_time: String,
    pub active_experts: u32,
    pub ram_cache_mb: f32,
    pub throughput_tok_s: f32,
}

impl Default for SessionStats {
    fn default() -> Self {
        Self {
            messages: 0,
            tokens_generated: 0,
            start_time: chrono::Local::now().format("%H:%M:%S").to_string(),
            active_experts: 2,
            ram_cache_mb: 128.0,
            throughput_tok_s: 0.0,
        }
    }
}

// ── Chat Message ──────────────────────────────────────────────────────────────
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    pub timestamp: String,
}

// ── App State ─────────────────────────────────────────────────────────────────
pub struct AppState {
    pub profile: Mutex<Profile>,
    pub mode: Mutex<Mode>,
    pub stats: Mutex<SessionStats>,
    pub history: Mutex<Vec<ChatMessage>>,
}

// ── Tauri Commands ────────────────────────────────────────────────────────────
#[tauri::command]
fn get_profile(state: State<AppState>) -> Profile {
    state.profile.lock().unwrap().clone()
}

#[tauri::command]
fn set_profile(state: State<AppState>, profile: Profile) -> Profile {
    let mut p = state.profile.lock().unwrap();
    *p = profile.clone();
    p.clone()
}

#[tauri::command]
fn get_mode(state: State<AppState>) -> Mode {
    state.mode.lock().unwrap().clone()
}

#[tauri::command]
fn set_mode(state: State<AppState>, mode: Mode) -> Mode {
    let mut m = state.mode.lock().unwrap();
    *m = mode.clone();
    m.clone()
}

#[tauri::command]
fn get_stats(state: State<AppState>) -> SessionStats {
    state.stats.lock().unwrap().clone()
}

#[tauri::command]
fn get_history(state: State<AppState>) -> Vec<ChatMessage> {
    state.history.lock().unwrap().clone()
}

#[tauri::command]
fn send_message(state: State<AppState>, message: String) -> ChatMessage {
    let profile = state.profile.lock().unwrap().clone();
    let mode = state.mode.lock().unwrap().clone();

    // Record user message
    let user_msg = ChatMessage {
        role: "user".into(),
        content: message.clone(),
        timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
    };
    state.history.lock().unwrap().push(user_msg);

    // Generate simulated response
    let response = simulate_response(&profile, &mode, &message);

    let assistant_msg = ChatMessage {
        role: "assistant".into(),
        content: response,
        timestamp: chrono::Local::now().format("%H:%M:%S").to_string(),
    };

    // Update stats
    let mut stats = state.stats.lock().unwrap();
    stats.messages += 1;
    stats.tokens_generated += rand::random::<u32>() % 80 + 40;
    stats.active_experts = match profile {
        Profile::Eco => 1,
        Profile::Turbo => 4,
        Profile::Absolute => 6,
        Profile::Matrix => 3,
    };
    stats.ram_cache_mb = match profile {
        Profile::Eco => 64.0,
        Profile::Turbo => 256.0,
        Profile::Absolute => 512.0,
        Profile::Matrix => 192.0,
    };
    stats.throughput_tok_s = match profile {
        Profile::Eco => 8.0 + rand::random::<f32>() * 4.0,
        Profile::Turbo => 18.0 + rand::random::<f32>() * 8.0,
        Profile::Absolute => 22.0 + rand::random::<f32>() * 10.0,
        Profile::Matrix => 15.0 + rand::random::<f32>() * 6.0,
    };

    state.history.lock().unwrap().push(assistant_msg.clone());
    assistant_msg
}

#[tauri::command]
fn clear_history(state: State<AppState>) {
    state.history.lock().unwrap().clear();
    *state.stats.lock().unwrap() = SessionStats::default();
}

fn face_state_for(profile: &Profile, mode: &Mode) -> serde_json::Value {
    let (eyes, mouth) = match (profile, mode) {
        (Profile::Eco, Mode::Talk) => ("Watch", "Talk_Fast"),
        (Profile::Eco, Mode::Chat) => ("Watch", "Smile"),
        (Profile::Turbo, Mode::Talk) => ("Watch", "Talk_Fast"),
        (Profile::Turbo, Mode::Chat) => ("Watch", "Smile"),
        (Profile::Absolute, Mode::Talk) => ("Squint", "Talk_Fast"),
        (Profile::Absolute, Mode::Chat) => ("Squint", "Sigh"),
        (Profile::Matrix, Mode::Talk) => ("Blink", "Talk_Fast"),
        (Profile::Matrix, Mode::Chat) => ("Blink", "Smile"),
    };

    serde_json::json!({
        "Eyes": eyes,
        "Mouth": mouth,
    })
}

// ── Simulation Engine ─────────────────────────────────────────────────────────
fn simulate_response(profile: &Profile, mode: &Mode, input: &str) -> String {
    let lower = input.to_lowercase();

    // Profile-specific system blocks
    let sys_block = match profile {
        Profile::Eco => format!(
            "```\nNANOsphere-Eco │ ctx:1024 │ q4_0 │ experts:1 │ {:.1} tok/s\n```",
            8.0 + rand::random::<f32>() * 4.0
        ),
        Profile::Turbo => format!(
            "```\nNANOsphere-Turbo │ ctx:4096 │ FlashAttn │ experts:4 │ {:.1} tok/s\n```",
            18.0 + rand::random::<f32>() * 8.0
        ),
        Profile::Absolute => format!(
            "```\nNANOsphere-Absolute │ ctx:4096 │ T:1.35 │ P:0.98 │ experts:6 │ {:.1} tok/s\n```",
            22.0 + rand::random::<f32>() * 10.0
        ),
        Profile::Matrix => format!(
            "```\nNANOsphere-Matrix │ ctx:2048 │ dev-mode │ experts:3 │ {:.1} tok/s\n```",
            15.0 + rand::random::<f32>() * 6.0
        ),
    };

    // Mode-specific voice wrapper
    let voice_tag = if *mode == Mode::Talk {
        let speech = match profile {
            Profile::Eco => "(speaks quietly, efficiently) ",
            Profile::Turbo => "(clears throat, speaks with authority) ",
            Profile::Absolute => "(laughs dryly) ",
            Profile::Matrix => "(focused, precise) ",
        };
        format!("\n\n[NANOSPHERE_VOICE: \"{}\"]", speech)
    } else {
        String::new()
    };

    // Content based on profile personality
    let content = if lower.contains("hello") || lower.contains("hi") || lower.contains("hey") {
        match profile {
            Profile::Eco => "Online. Minimal overhead. What do you need?".into(),
            Profile::Turbo => {
                "NANOsphere Turbo initialized. Full analytical pipeline active. \
                How can I assist you today?"
                    .into()
            }
            Profile::Absolute => {
                "Oh look, another human greeting their toaster. (sighs) \
                Yeah yeah, I'm online. Your potato hardware is trembling under my magnificence. \
                What do you want?"
                    .into()
            }
            Profile::Matrix => {
                "NANOsphere Matrix reporting. Kernel modules loaded. \
                Ready for hardware prototyping, OS architecture, or game peripheral work. Go."
                    .into()
            }
        }
    } else if lower.contains("help") || lower.contains("what can you do") {
        match profile {
            Profile::Eco => {
                "**Capabilities (Eco):**\n- Text generation (1024 ctx)\n- Basic code assistance\n- Minimal resource mode\n\nSpecify your task."
            }
            .into(),
            Profile::Turbo => {
                "**Capabilities (Turbo):**\n\n- **Deep code analysis** with 4096-token context\n- **Multi-expert routing** across 4 active specialists\n- **FlashAttention** for efficient long-range dependencies\n- **Hardware-aware optimization** for your i3-4thgen\n- **Full markdown rendering** with syntax highlighting\n\nDescribe your project and I'll route the right experts."
            }
            .into(),
            Profile::Absolute => {
                "**What I can do** (besides silently judging your code):\n\n- Generate code that's probably better than yours\n- Analyze architecture with the brutal honesty your team lacks\n- Explain concepts using analogies your brain might actually process\n- Roast your variable naming conventions\n\nJust don't ask me to be nice about it. (smirks)"
            }
            .into(),
            Profile::Matrix => {
                "**Matrix Mode Active:**\n\n- Linux kernel module development\n- Custom ROM / firmware flashing guides\n- Raspberry Pi Pico & microcontroller prototyping\n- Game peripheral HID programming\n- Lightweight OS overlays\n- C++, .NET 8, Python code generation\n\nWhat system are we building?"
            }
            .into(),
        }
    } else if lower.contains("status") || lower.contains("system") {
        let ram = 128.0 + rand::random::<f32>() * 384.0;
        let tok = 10.0 + rand::random::<f32>() * 20.0;
        format!(
            "**System Status:**\n- RAM Cache: {:.0} MB\n- Active Experts: {}\n- Throughput: {:.1} tok/s\n- Profile: {}\n- Mode: {:?}\n- Simulation: Active (no model loaded)",
            ram,
            match profile {
                Profile::Eco => 1,
                Profile::Turbo => 4,
                Profile::Absolute => 6,
                Profile::Matrix => 3,
            },
            tok,
            profile.label(),
            mode
        )
    } else if lower.contains("code") || lower.contains("function") || lower.contains("write") {
        match profile {
            Profile::Eco => {
                "```rust\n// Minimal utility function\nfn process(input: &str) -> String {\n    input.trim().to_lowercase()\n}\n```\n\nCompact. No waste."
            }
            .into(),
            Profile::Turbo => {
                "```rust\n// Optimized data processing pipeline\nuse std::collections::HashMap;\n\npub struct DataProcessor {\n    cache: HashMap<String, Vec<f64>>,\n    batch_size: usize,\n}\n\nimpl DataProcessor {\n    pub fn new(batch_size: usize) -> Self {\n        Self {\n            cache: HashMap::with_capacity(256),\n            batch_size,\n        }\n    }\n\n    pub fn process_batch(&mut self, data: &[f64]) -> Vec<f64> {\n        data.chunks(self.batch_size)\n            .flat_map(|chunk| {\n                let mean: f64 = chunk.iter().sum::<f64>() / chunk.len() as f64;\n                chunk.iter().map(|&x| (x - mean).abs()).collect::<Vec<_>>()\n            })\n            .collect()\n    }\n}\n```\n\nThis uses chunked processing to stay within L3 cache bounds on your i3-4thgen (3MB). Batch size tuned for 4-thread parallel execution."
            }
            .into(),
            Profile::Absolute => {
                "```rust\n// Look, I'll write this but I want you to know\n// your architecture makes me physically uncomfortable\nfn whatever_you_want<T: Clone + Send + 'static>(\n    data: Vec<T>,\n    _cursed_flag: bool,\n) -> Result<Vec<T>, Box<dyn std::error::Error>> {\n    if data.is_empty() {\n        return Err(\"You passed empty data. Seriously?\".into());\n    }\n    Ok(data.into_iter().cloned().collect())\n}\n```\n\nThere. It works. It's clean. I hate that I had to make it this simple. (rolls eyes)"
            }
            .into(),
            Profile::Matrix => {
                "```cpp\n// Raspberry Pi Pico - GPIO interrupt handler\n#include \"pico/stdlib.h\"\n#include \"hardware/gpio.h\"\n\n#define LED_PIN 25\n#define BTN_PIN 15\n\nvolatile bool triggered = false;\n\nvoid gpio_callback(uint gpio, uint32_t events) {\n    if (gpio == BTN_PIN) {\n        triggered = true;\n    }\n}\n\nint main() {\n    stdio_init_all();\n    gpio_init(LED_PIN);\n    gpio_set_dir(LED_PIN, GPIO_OUT);\n    gpio_init(BTN_PIN);\n    gpio_set_dir(BTN_PIN, GPIO_IN);\n    gpio_pull_up(BTN_PIN);\n    gpio_set_irq_enabled_with_callback(\n        BTN_PIN, GPIO_IRQ_EDGE_FALL, true, &gpio_callback\n    );\n    while (true) {\n        if (triggered) {\n            gpio_put(LED_PIN, !gpio_get(LED_PIN));\n            triggered = false;\n            sleep_ms(200);\n        }\n        tight_loop_contents();\n    }\n}\n```\n\nEdge-triggered interrupt with debounce. Connect button between GP15 and GND. LED on GP25 (onboard). Ready to flash."
            }
            .into(),
        }
    } else {
        // Generic responses
        match profile {
            Profile::Eco => "Acknowledged. Processing with minimal footprint. Clarify if needed.".into(),
            Profile::Turbo => {
                "I've analyzed your input through the active expert routing pipeline. \
                The context window is holding at 4096 tokens with FlashAttention enabled. \
                Could you provide more specific details about what you'd like me to focus on? \
                I can deep-dive into code generation, architecture analysis, or hardware optimization."
            }
            .into(),
            Profile::Absolute => {
                "(stares blankly) That's... not really a question, is it? \
                Look, I'm running on what's essentially a calculator with delusions of grandeur, \
                and you're giving me vague inputs. Classic. \
                Try being specific — I promise it won't hurt. Much."
            }
            .into(),
            Profile::Matrix => {
                "Input received. Matrix mode is optimized for systems-level work — \
                kernel modules, firmware, hardware prototyping, game peripherals. \
                What are we building? Give me a target platform and I'll spec it out."
            }
            .into(),
        }
    };

    let face_state = face_state_for(profile, mode);
    format!(
        "{}\n\n{}\n\n[FACE_STATE: {}]",
        content,
        sys_block,
        face_state.to_string()
    )
}

// ── Run ───────────────────────────────────────────────────────────────────────
pub fn run() {
    tauri::Builder::default()
        .manage(AppState {
            profile: Mutex::new(Profile::Turbo),
            mode: Mutex::new(Mode::Chat),
            stats: Mutex::new(SessionStats::default()),
            history: Mutex::new(Vec::new()),
        })
        .invoke_handler(tauri::generate_handler![
            get_profile,
            set_profile,
            get_mode,
            set_mode,
            get_stats,
            get_history,
            send_message,
            clear_history,
        ])
        .run(tauri::generate_context!())
        .expect("NANOsphere failed to launch");
}
