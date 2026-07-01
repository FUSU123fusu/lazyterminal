//! Prompt-engine presets.
//!
//! Each preset is a (label, kind, source) triple. `source` is either a URL to
//! fetch (official preset hosted by the engine) or an inline blob (a custom
//! `lazyterminal` preset we ship in-tree).

use crate::catalog::PromptEngineKind;
use crate::i18n::Lang;

#[derive(Debug, Clone)]
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    pub engine: PromptEngineKind,
    pub source: PresetSource,
    pub note: &'static str,
}

impl Preset {
    /// Localized preset name (mostly proper nouns → verbatim; translates the
    /// "recommended"/"official" suffix).
    pub fn name_i18n(&self, lang: Lang) -> String {
        if lang == Lang::Zh {
            if let Some(zh) = preset_name_zh(self.id) {
                return zh.to_string();
            }
        }
        self.name.to_string()
    }
    /// Localized note. Falls back to English if no Chinese translation exists.
    pub fn note_i18n(&self, lang: Lang) -> String {
        if lang == Lang::Zh {
            if let Some(zh) = preset_note_zh(self.id) {
                return zh.to_string();
            }
        }
        self.note.to_string()
    }
}

/// Chinese translations for preset names, keyed by `Preset::id`.
fn preset_name_zh(id: &str) -> Option<&'static str> {
    Some(match id {
        "omp-lazy" => "lazyterminal（推荐）",
        "omp-clean" => "lazyterminal · 极简",
        "omp-thecyberden" => "thecyberden（官方）",
        "omp-powerlevel10k_rainbow" => "powerlevel10k_rainbow（官方）",
        "omp-catppuccin" => "catppuccin_mocha（官方）",
        "omp-tokyo" => "tokyonight_storm（官方）",
        "starship-lazy" => "lazyterminal（推荐）",
        "starship-pastel" => "pastel-powerline（官方）",
        "starship-nerd" => "nerd-font-symbols（官方）",
        "starship-jetpack" => "jetpack（官方）",
        "starship-no-nerd" => "no-nerd-font（官方）",
        "omz-powerlevel10k" => "Powerlevel10k（即时提示）",
        "omz-agnoster" => "agnoster（内置）",
        "omz-robbyrussell" => "robbyrussell（默认）",
        "omz-lazy" => "lazyterminal · 极简",
        "omf-bobthefish" => "bobthefish",
        "omf-default" => "default",
        _ => return None,
    })
}

/// Chinese translations for preset notes, keyed by `Preset::id`.
fn preset_note_zh(id: &str) -> Option<&'static str> {
    Some(match id {
        "omp-lazy" => "我们的精调预设：双行、感知 git、Nerd Font 图标、快速。",
        "omp-clean" => "单行、低噪音。适合窄终端。",
        "omp-thecyberden" => "官方：信息丰富的多段提示符。",
        "omp-powerlevel10k_rainbow" => "官方：p10k 风格彩虹分段。",
        "omp-catppuccin" => "官方：柔和的 Catppuccin Mocha 配色。",
        "omp-tokyo" => "官方：TokyoNight Storm 配色。",
        "starship-lazy" => "我们的精调预设：双行、感知 git、Nerd Font 图标。",
        "starship-pastel" => "官方预设。",
        "starship-nerd" => "官方：Nerd Font 符号覆盖。",
        "starship-jetpack" => "官方预设。",
        "starship-no-nerd" => "官方：无需 Nerd Font 也可使用。",
        "omz-powerlevel10k" => "设置主题变量。需另行安装 p10k 插件。",
        "omz-agnoster" => "经典箭头风格主题。",
        "omz-robbyrussell" => "Oh My Zsh 内置默认主题。",
        "omz-lazy" => "我们挑选的一个安静内置主题。",
        "omf-bobthefish" => "流行的 powerline 风格主题，带 Nerd Font 字形。",
        "omf-default" => "Oh My Fish 内置默认主题。",
        _ => return None,
    })
}

#[derive(Debug, Clone)]
pub enum PresetSource {
    /// Fetch this URL and write the body verbatim to the theme file.
    Url(&'static str),
    /// Write this inline string verbatim to the theme file.
    Inline(&'static str),
}

/// File extension the theme file should get for this engine.
pub fn theme_filename(engine: PromptEngineKind) -> &'static str {
    match engine {
        PromptEngineKind::OhMyPosh => "theme.omp.json",
        PromptEngineKind::Starship => "starship.toml",
        PromptEngineKind::OhMyZsh => ".zsh-theme",
        PromptEngineKind::OhMyFish => "fish_theme.fish",
    }
}

pub fn presets_for(engine: PromptEngineKind) -> Vec<Preset> {
    match engine {
        PromptEngineKind::OhMyPosh => oh_my_posh_presets(),
        PromptEngineKind::Starship => starship_presets(),
        PromptEngineKind::OhMyZsh => oh_my_zsh_presets(),
        PromptEngineKind::OhMyFish => oh_my_fish_presets(),
    }
}

fn oh_my_posh_presets() -> Vec<Preset> {
    vec![
        Preset {
            id: "omp-lazy",
            name: "lazyterminal (recommended)",
            engine: PromptEngineKind::OhMyPosh,
            source: PresetSource::Inline(OMP_LAZY),
            note: "Our tuned preset: two-line, git-aware, Nerd Font icons, fast.",
        },
        Preset {
            id: "omp-clean",
            name: "lazyterminal · minimal",
            engine: PromptEngineKind::OhMyPosh,
            source: PresetSource::Inline(OMP_MINIMAL),
            note: "Single-line, low-noise. Good for narrow terminals.",
        },
        Preset {
            id: "omp-thecyberden",
            name: "thecyberden (official)",
            engine: PromptEngineKind::OhMyPosh,
            source: PresetSource::Url("https://raw.githubusercontent.com/JanDeDobbeleer/oh-my-posh/v$(oh-my-posh)/themes/thecyberden.omp.json"),
            // That URL uses a shell variable; installer swaps the tag at install time.
            note: "Official: rich multi-segment prompt with lots of context.",
        },
        Preset {
            id: "omp-powerlevel10k_rainbow",
            name: "powerlevel10k_rainbow (official)",
            engine: PromptEngineKind::OhMyPosh,
            source: PresetSource::Url("https://raw.githubusercontent.com/JanDeDobbeleer/oh-my-posh/main/themes/powerlevel10k_rainbow.omp.json"),
            note: "Official: p10k-style rainbow segments.",
        },
        Preset {
            id: "omp-catppuccin",
            name: "catppuccin_mocha (official)",
            engine: PromptEngineKind::OhMyPosh,
            source: PresetSource::Url("https://raw.githubusercontent.com/JanDeDobbeleer/oh-my-posh/main/themes/catppuccin_mocha.omp.json"),
            note: "Official: soft Catppuccin Mocha palette.",
        },
        Preset {
            id: "omp-tokyo",
            name: "tokyonight_storm (official)",
            engine: PromptEngineKind::OhMyPosh,
            source: PresetSource::Url("https://raw.githubusercontent.com/JanDeDobbeleer/oh-my-posh/main/themes/tokyonight_storm.omp.json"),
            note: "Official: TokyoNight Storm palette.",
        },
    ]
}

fn starship_presets() -> Vec<Preset> {
    vec![
        Preset {
            id: "starship-lazy",
            name: "lazyterminal (recommended)",
            engine: PromptEngineKind::Starship,
            source: PresetSource::Inline(STARSHIP_LAZY),
            note: "Our tuned preset: two-line, git-aware, Nerd Font icons.",
        },
        Preset {
            id: "starship-pastel",
            name: "pastel-powerline (official)",
            engine: PromptEngineKind::Starship,
            source: PresetSource::Url("https://raw.githubusercontent.com/starship/starship/master/docs/public/presets/toml/pastel-powerline.toml"),
            note: "Official preset.",
        },
        Preset {
            id: "starship-nerd",
            name: "nerd-font-symbols (official)",
            engine: PromptEngineKind::Starship,
            source: PresetSource::Url("https://raw.githubusercontent.com/starship/starship/master/docs/public/presets/toml/nerd-font-symbols.toml"),
            note: "Official: Nerd Font symbol overrides.",
        },
        Preset {
            id: "starship-jetpack",
            name: "jetpack (official)",
            engine: PromptEngineKind::Starship,
            source: PresetSource::Url("https://raw.githubusercontent.com/starship/starship/master/docs/public/presets/toml/jetpack.toml"),
            note: "Official preset.",
        },
        Preset {
            id: "starship-no-nerd",
            name: "no-nerd-font (official)",
            engine: PromptEngineKind::Starship,
            source: PresetSource::Url("https://raw.githubusercontent.com/starship/starship/master/docs/public/presets/toml/no-nerd-font.toml"),
            note: "Official: works without a Nerd Font.",
        },
    ]
}

fn oh_my_zsh_presets() -> Vec<Preset> {
    vec![
        Preset {
            id: "omz-powerlevel10k",
            name: "Powerlevel10k (instant prompt)",
            engine: PromptEngineKind::OhMyZsh,
            source: PresetSource::Inline("ZSH_THEME=\"powerlevel10k/powerlevel10k\""),
            note: "Sets the theme var. Requires the p10k plugin installed separately.",
        },
        Preset {
            id: "omz-agnoster",
            name: "agnoster (built-in)",
            engine: PromptEngineKind::OhMyZsh,
            source: PresetSource::Inline("ZSH_THEME=\"agnoster\""),
            note: "Classic arrow-style theme.",
        },
        Preset {
            id: "omz-robbyrussell",
            name: "robbyrussell (default)",
            engine: PromptEngineKind::OhMyZsh,
            source: PresetSource::Inline("ZSH_THEME=\"robbyrussell\""),
            note: "Oh My Zsh's built-in default.",
        },
        Preset {
            id: "omz-lazy",
            name: "lazyterminal · minimal",
            engine: PromptEngineKind::OhMyZsh,
            source: PresetSource::Inline("ZSH_THEME=\"mh\""),
            note: "Our pick of a quiet built-in theme.",
        },
    ]
}

fn oh_my_fish_presets() -> Vec<Preset> {
    vec![
        Preset {
            id: "omf-bobthefish",
            name: "bobthefish",
            engine: PromptEngineKind::OhMyFish,
            source: PresetSource::Inline("omf install bobthefish; omf theme bobthefish"),
            note: "Popular powerline-style theme with Nerd Font glyphs.",
        },
        Preset {
            id: "omf-default",
            name: "default",
            engine: PromptEngineKind::OhMyFish,
            source: PresetSource::Inline("omf theme default"),
            note: "Oh My Fish's built-in default.",
        },
    ]
}

// ───────────── Inline presets ─────────────

const OMP_LAZY: &str = r##"{
  "$schema": "https://raw.githubusercontent.com/JanDeDobbeleer/oh-my-posh/main/themes/schema.json",
  "version": 3,
  "final_space": true,
  "blocks": [
    {
      "type": "prompt",
      "alignment": "left",
      "newline": true,
      "segments": [
        { "type": "os",        "style": "diamond", "background": "#3b4252", "foreground": "#e5e9f0", "leading_diamond": "", "trailing_diamond": "" },
        { "type": "path",      "style": "powerline", "powerline_symbol": "", "background": "#4c566a", "foreground": "#eceff4", "properties": { "style": "folder" } },
        { "type": "git",       "style": "powerline", "powerline_symbol": "", "background": "#a3be8c", "foreground": "#2e3440", "properties": { "branch_icon": " ", "fetch_status": true } },
        { "type": "python",    "style": "powerline", "powerline_symbol": "", "background": "#81a1c1", "foreground": "#2e3440" }
      ]
    },
    {
      "type": "prompt",
      "alignment": "right",
      "segments": [
        { "type": "executiontime", "style": "plain", "foreground": "#d8dee9", "properties": { "threshold": 1500 } },
        { "type": "time",          "style": "plain", "foreground": "#d8dee9" }
      ]
    },
    {
      "type": "prompt",
      "alignment": "left",
      "newline": true,
      "segments": [
        { "type": "text", "style": "plain", "foreground": "#88c0d0", "template": "❯" }
      ]
    }
  ]
}
"##;

const OMP_MINIMAL: &str = r##"{
  "$schema": "https://raw.githubusercontent.com/JanDeDobbeleer/oh-my-posh/main/themes/schema.json",
  "version": 3,
  "final_space": true,
  "blocks": [
    {
      "type": "prompt",
      "alignment": "left",
      "segments": [
        { "type": "path", "style": "plain", "foreground": "#81a1c1", "properties": { "style": "folder" } },
        { "type": "git",  "style": "plain", "foreground": "#a3be8c", "properties": { "branch_icon": "", "fetch_status": true }, "template": " {{ .HEAD }}" },
        { "type": "text", "style": "plain", "foreground": "#88c0d0", "template": " ❯" }
      ]
    }
  ]
}
"##;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::PromptEngineKind;

    fn all_presets() -> Vec<Preset> {
        let mut all = Vec::new();
        for engine in &[
            PromptEngineKind::OhMyPosh,
            PromptEngineKind::Starship,
            PromptEngineKind::OhMyZsh,
            PromptEngineKind::OhMyFish,
        ] {
            all.extend(presets_for(*engine));
        }
        all
    }

    #[test]
    fn test_presets_for_each_engine() {
        for engine in &[
            PromptEngineKind::OhMyPosh,
            PromptEngineKind::Starship,
            PromptEngineKind::OhMyZsh,
            PromptEngineKind::OhMyFish,
        ] {
            let presets = presets_for(*engine);
            assert!(
                presets.len() >= 2,
                "engine {:?} should have at least 2 presets, got {}",
                engine,
                presets.len()
            );
        }
    }

    #[test]
    fn test_preset_names_non_empty() {
        for preset in all_presets() {
            assert!(
                !preset.id.is_empty(),
                "preset id is empty; name={:?}",
                preset.name
            );
            assert!(
                !preset.name.is_empty(),
                "preset name is empty; id={:?}",
                preset.id
            );
        }
    }

    #[test]
    fn test_theme_filename_per_engine() {
        assert_eq!(theme_filename(PromptEngineKind::OhMyPosh), "theme.omp.json");
        assert_eq!(theme_filename(PromptEngineKind::Starship), "starship.toml");
        assert_eq!(theme_filename(PromptEngineKind::OhMyZsh), ".zsh-theme");
        assert_eq!(theme_filename(PromptEngineKind::OhMyFish), "fish_theme.fish");
    }

    #[test]
    fn test_preset_i18n_names() {
        for preset in all_presets() {
            let en_name = preset.name_i18n(Lang::En);
            let zh_name = preset.name_i18n(Lang::Zh);
            // Both languages should produce non-empty names.
            assert!(
                !en_name.is_empty(),
                "English name is empty; id={:?}",
                preset.id
            );
            assert!(
                !zh_name.is_empty(),
                "Chinese name is empty; id={:?}",
                preset.id
            );
            // Chinese names should differ from English names when a proper translation
            // exists (proper nouns like "bobthefish" may share the same string).
            if en_name == zh_name {
                // Identical is acceptable for proper nouns with no separate
                // Chinese rendering. Verify that a translation entry exists.
                assert!(
                    super::preset_name_zh(preset.id).is_some(),
                    "id={:?}: identical EN/ZH name but no translation entry",
                    preset.id,
                );
            } else {
                assert!(
                    super::preset_name_zh(preset.id).is_some(),
                    "id={:?}: different EN ({:?}) / ZH ({:?}) names but no translation entry",
                    preset.id,
                    en_name,
                    zh_name,
                );
            }
        }
    }
}

const STARSHIP_LAZY: &str = r#"# lazyterminal · Starship preset
format = """
$directory\
$git_branch\
$git_status\
$python\
$nodejs\
$rust\
$golang\
$cmd_duration\
$line_break\
$character"""

[character]
success_symbol = "[❯](bold cyan)"
error_symbol = "[✗](bold red)"

[directory]
style = "bold blue"
truncation_length = 3
truncate_to_repo = true

[git_branch]
symbol = " "
style = "bold green"

[git_status]
style = "bold yellow"

[cmd_duration]
min_time = 1500
format = " took [$duration](bold yellow) "

[python]
symbol = " "
style = "bold blue"

[nodejs]
symbol = " "
style = "bold green"

[rust]
symbol = " "
style = "bold red"

[golang]
symbol = " "
style = "bold cyan"
"#;
