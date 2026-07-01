//! Safety check: verify each [`InstallOutcome`] actually landed.
//!
//! The point of this stage is honesty — surface anything that silently failed
//! (binary not on PATH, shell rc not wired, font not registered, missing deps).

use std::path::Path;

use crate::detect::Environment;
use crate::i18n::{Lang, Text};
use crate::install::{InstallOutcome, Status, Verify};

#[derive(Debug, Clone)]
pub struct CheckResult {
    pub label: String,
    pub ok: bool,
    pub detail: String,
}

impl CheckResult {
    pub fn ok_label(&self) -> &'static str {
        if self.ok {
            "✓"
        } else {
            "✗"
        }
    }
}

/// Verify a list of outcomes against the live environment.
pub fn verify_all(outcomes: &[InstallOutcome], env: &Environment, lang: Lang) -> Vec<CheckResult> {
    outcomes.iter().map(|o| verify_one(o, env, lang)).collect()
}

fn verify_one(o: &InstallOutcome, env: &Environment, lang: Lang) -> CheckResult {
    // Skipped items are trivially "ok" (nothing was supposed to happen).
    if o.status == Status::Skipped {
        return CheckResult {
            label: o.label.clone(),
            ok: true,
            detail: Text::VSkipped.render(lang),
        };
    }

    let (ok, detail) = match &o.verify {
        Verify::BinaryOnPath(bin) => {
            if bin.is_empty() {
                (true, Text::VNoBinary.render(lang))
            } else if which::which(bin).is_ok() {
                (true, Text::VBinaryOnPath(bin.clone()).render(lang))
            } else {
                (false, Text::VBinaryMissing(bin.clone()).render(lang))
            }
        }
        Verify::PathExists(p) => {
            if p.exists() {
                (true, Text::VExists(p.display().to_string()).render(lang))
            } else {
                (false, Text::VMissing(p.display().to_string()).render(lang))
            }
        }
        Verify::ShellConfigContains(snippet) => {
            // Read the relevant config and look for the snippet.
            let cfg = env.shell_config_path.as_deref();
            match cfg {
                Some(c) if c.exists() => {
                    let body = std::fs::read_to_string(c).unwrap_or_default();
                    if body.contains(snippet.trim()) || body.contains(snippet) {
                        (true, Text::VFoundIn(c.display().to_string()).render(lang))
                    } else {
                        (
                            false,
                            Text::VNotFoundIn(c.display().to_string()).render(lang),
                        )
                    }
                }
                Some(c) => (
                    false,
                    Text::VConfigAbsent(c.display().to_string()).render(lang),
                ),
                None => (false, Text::VUnknownConfig.render(lang)),
            }
        }
        Verify::FontFamily(name) => {
            // We can't reliably enumerate installed fonts without platform APIs,
            // so we check that at least one font file landed in the user fonts dir.
            let pair = match crate::install::user_fonts_dir_pub(env) {
                Some(dir) if dir.exists() => {
                    let count = count_font_files(&dir);
                    if count > 0 {
                        (
                            true,
                            Text::VFontCount(count, dir.display().to_string()).render(lang),
                        )
                    } else {
                        (
                            false,
                            Text::VNoFontFiles(dir.display().to_string()).render(lang),
                        )
                    }
                }
                Some(dir) => (
                    false,
                    Text::VFontsDirMissing(dir.display().to_string()).render(lang),
                ),
                None => (false, Text::VCantDetermineFontsDir.render(lang)),
            };
            // Prepend the font family name for context.
            (pair.0, format!("{}: {}", name, pair.1))
        }
        Verify::Custom(text) => (true, text.clone()),
    };

    let status_allows_success = !matches!(o.status, Status::Failed | Status::ManualRequired);
    CheckResult {
        label: o.label.clone(),
        ok: ok && status_allows_success,
        detail: if o.status == Status::ManualRequired {
            Text::VManualPending(detail).render(lang)
        } else if o.status == Status::Failed {
            Text::VInstallFailed(detail).render(lang)
        } else {
            detail
        },
    }
}

/// Count `.ttf`/`.otf`/`.ttc` files (non-recursive is fine for user dirs).
fn count_font_files(dir: &Path) -> usize {
    let rd = match std::fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return 0,
    };
    let mut n = 0;
    for e in rd.flatten() {
        let p = e.path();
        if let Some(ext) = p.extension().and_then(|x| x.to_str()) {
            let ext = ext.to_lowercase();
            if ext == "ttf" || ext == "otf" || ext == "ttc" {
                n += 1;
            }
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::ShellKind;
    use crate::detect::Os;

    fn env() -> Environment {
        Environment {
            os: Os::Windows,
            arch: "x86_64".to_string(),
            terminal: "test".to_string(),
            shell: ShellKind::PowerShell,
            shell_config_path: None,
            home: None,
        }
    }

    #[test]
    fn applied_binary_missing_is_not_ok() {
        let outcome = InstallOutcome::applied(
            "missing",
            "claimed installed",
            Verify::BinaryOnPath("__lazyterminal_definitely_missing_binary__".to_string()),
        );

        let result = verify_all(&[outcome], &env(), Lang::En);

        assert_eq!(result.len(), 1);
        assert!(!result[0].ok);
        assert!(result[0].detail.contains("NOT on PATH"));
    }

    #[test]
    fn failed_outcome_is_not_ok() {
        let outcome = InstallOutcome::failed("failed", "boom");

        let result = verify_all(&[outcome], &env(), Lang::En);

        assert_eq!(result.len(), 1);
        assert!(!result[0].ok);
        assert!(result[0].detail.contains("Install failed"));
    }

    #[test]
    fn manual_required_outcome_is_not_ok_when_verify_fails() {
        let outcome = InstallOutcome::manual(
            "manual",
            "needs user",
            Verify::BinaryOnPath("__lazyterminal_manual_missing_binary__".to_string()),
        );

        let result = verify_all(&[outcome], &env(), Lang::En);

        assert_eq!(result.len(), 1);
        assert!(!result[0].ok);
        assert!(result[0].detail.contains("Manual step pending"));
    }
}
