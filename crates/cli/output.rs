use core::fmt::Debug;
use std::process::ExitCode;

use jjpwrgem_parse::{diagnostics::Diagnostic, format::LineEnding};
use jjpwrgem_ui::{BasicErrorMessage, Style};

pub struct Output {
    pub stdout: Option<String>,
    pub stderr: Option<String>,
    pub exit_code: ExitCode,
}

impl Output {
    pub fn success(stdout: impl Into<String>, line_ending: LineEnding) -> Self {
        let mut stdout = stdout.into();
        stdout.push_str(line_ending.as_str());
        Output {
            stdout: Some(stdout),
            stderr: None,
            exit_code: ExitCode::SUCCESS,
        }
    }

    pub fn failure(stderr: impl Into<String>) -> Self {
        Output {
            stdout: None,
            stderr: Some(stderr.into()),
            exit_code: ExitCode::FAILURE,
        }
    }

    pub fn failure_diagnostics(errors: &[jjpwrgem_parse::Error], style: Style) -> Self {
        let mut rendered = errors
            .iter()
            .map(|error| style.render_diagnostic(Diagnostic::from(error)))
            .collect::<Vec<_>>();
        if errors.len() > 1 {
            rendered.push(style.render_message(BasicErrorMessage {
                error: format!("found {} errors", errors.len()),
                help: None,
            }));
        }
        Output {
            stdout: None,
            stderr: Some(rendered.join("\n\n")),
            exit_code: ExitCode::FAILURE,
        }
    }
}

impl Debug for Output {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let stdout = self.stdout.as_deref().unwrap_or("<empty>");
        let stderr = self.stderr.as_deref().unwrap_or("<empty>");
        write!(f, "stdout --- \n{stdout}\nstderr --- \n{stderr}")
    }
}
