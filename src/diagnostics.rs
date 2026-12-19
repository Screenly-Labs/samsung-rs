//! A one-call health report, for monitoring and support tickets.

use std::fmt::Write as _;

use crate::Display;
use crate::protocol::{Error, Result};
use crate::transport::Transport;
use crate::types::{ErrorStatus, Status};

/// Everything [`snapshot`] could read. A field the display refused or
/// did not answer is `None`, with the reason in [`errors`](Self::errors).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// Model name.
    pub model_name: Option<String>,
    /// Serial number.
    pub serial_number: Option<String>,
    /// Firmware version.
    pub software_version: Option<String>,
    /// Power, volume, mute, input and picture size.
    pub status: Option<Status>,
    /// Hardware health.
    pub error_status: Option<ErrorStatus>,
    /// Total panel-on time in minutes.
    pub panel_on_minutes: Option<u64>,
    /// `(field, error)` for each field that could not be read.
    pub errors: Vec<(&'static str, String)>,
}

/// Read the report. Fails only when the display does not answer the
/// first request (status) at all; a field it refuses, as many are while
/// it is off, is recorded and skipped.
pub fn snapshot<T: Transport>(display: &mut Display<T>) -> Result<Snapshot> {
    let mut s = Snapshot::default();
    match display.status() {
        Ok(status) => s.status = Some(status),
        Err(err @ (Error::Timeout | Error::Io(_))) => return Err(err),
        Err(err) => s.errors.push(("status", err.to_string())),
    }
    s.model_name = field(&mut s.errors, "model_name", display.model_name());
    s.serial_number = field(&mut s.errors, "serial_number", display.serial_number());
    s.software_version = field(
        &mut s.errors,
        "software_version",
        display.software_version(),
    );
    s.error_status = field(&mut s.errors, "error_status", display.error_status());
    s.panel_on_minutes = field(&mut s.errors, "panel_on_minutes", display.panel_on_time());
    Ok(s)
}

fn field<T>(
    errors: &mut Vec<(&'static str, String)>,
    name: &'static str,
    r: Result<T>,
) -> Option<T> {
    r.map_err(|err| {
        log::debug!("diagnostics: {name}: {err}");
        errors.push((name, err.to_string()));
    })
    .ok()
}

impl Snapshot {
    /// The report as one line of JSON.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut o = Object::default();
        o.text("model_name", self.model_name.as_deref());
        o.text("serial_number", self.serial_number.as_deref());
        o.text("software_version", self.software_version.as_deref());
        match &self.status {
            Some(s) => {
                let mut st = Object::default();
                st.text("power", Some(s.power.name()));
                st.number("volume", s.volume.map(u64::from));
                st.text("mute", Some(s.mute.name()));
                st.text("input", Some(s.input.name()));
                st.number("input_code", Some(u64::from(s.input.value())));
                st.text("aspect", Some(s.aspect.name()));
                o.raw("status", &st.finish());
            }
            None => o.raw("status", "null"),
        }
        match &self.error_status {
            Some(e) => {
                let mut es = Object::default();
                es.raw("lamp_error", bool_json(e.lamp_error));
                es.raw("temperature_error", bool_json(e.temperature_error));
                es.text("brightness_sensor", Some(e.brightness_sensor.name()));
                es.text("signal", Some(e.signal.name()));
                es.number("temperature_c", Some(u64::from(e.temperature)));
                es.text("fan", Some(e.fan.name()));
                o.raw("error_status", &es.finish());
            }
            None => o.raw("error_status", "null"),
        }
        o.number("panel_on_minutes", self.panel_on_minutes);
        let mut errors = Object::default();
        for (name, err) in &self.errors {
            errors.text(name, Some(err));
        }
        o.raw("errors", &errors.finish());
        o.finish()
    }
}

fn bool_json(b: bool) -> &'static str {
    if b { "true" } else { "false" }
}

#[derive(Default)]
struct Object(String);

impl Object {
    fn key(&mut self, key: &str) {
        self.0.push(if self.0.is_empty() { '{' } else { ',' });
        string(&mut self.0, key);
        self.0.push(':');
    }

    fn raw(&mut self, key: &str, value: &str) {
        self.key(key);
        self.0.push_str(value);
    }

    fn text(&mut self, key: &str, value: Option<&str>) {
        self.key(key);
        match value {
            Some(v) => string(&mut self.0, v),
            None => self.0.push_str("null"),
        }
    }

    fn number(&mut self, key: &str, value: Option<u64>) {
        self.key(key);
        match value {
            Some(v) => {
                let _ = write!(self.0, "{v}");
            }
            None => self.0.push_str("null"),
        }
    }

    fn finish(mut self) -> String {
        if self.0.is_empty() {
            self.0.push('{');
        }
        self.0.push('}');
        self.0
    }
}

fn string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands as cmd;
    use crate::transport::MockTransport;

    #[test]
    fn reads_everything_from_a_display_that_is_on() {
        let mut d = Display::new(
            MockTransport::new()
                .expect_ack(cmd::STATUS, 0, &[], &[1, 20, 0, 0x21, 0x10, 0, 0])
                .expect_ack(cmd::MODEL_NAME, 0, &[], b"QM55R")
                .expect_ack(cmd::SERIAL_NUMBER, 0, &[], b"SN\"1")
                .expect_ack(cmd::SOFTWARE_VERSION, 0, &[], b"FW-1")
                .expect_ack(cmd::ERROR_STATUS, 0, &[], &[0, 0, 2, 0, 38, 0])
                .expect_ack(cmd::PANEL_ON_TIME, 0, &[], &[0, 6]),
        );
        let s = snapshot(&mut d).unwrap();
        assert_eq!(s.errors, []);
        assert_eq!(
            s.to_json(),
            concat!(
                r#"{"model_name":"QM55R","serial_number":"SN\"1","software_version":"FW-1","#,
                r#""status":{"power":"on","volume":20,"mute":"off","input":"hdmi1","input_code":33,"aspect":"pc_16_9"},"#,
                r#""error_status":{"lamp_error":false,"temperature_error":false,"brightness_sensor":"normal","signal":"normal","temperature_c":38,"fan":"normal"},"#,
                r#""panel_on_minutes":60,"errors":{}}"#
            )
        );
        d.into_transport().assert_done();
    }

    #[test]
    fn records_refused_fields() {
        let mut d = Display::new(
            MockTransport::new()
                .expect_ack(cmd::STATUS, 0, &[], &[0, 0xFF, 0xFF, 0x21, 0x10, 0, 0])
                .expect_nak(cmd::MODEL_NAME, 0, &[], 1)
                .expect_ack(cmd::SERIAL_NUMBER, 0, &[], b"SN")
                .expect_silence(cmd::SOFTWARE_VERSION, 0, &[])
                .expect_nak(cmd::ERROR_STATUS, 0, &[], 1)
                .expect_nak(cmd::PANEL_ON_TIME, 0, &[], 1),
        );
        let s = snapshot(&mut d).unwrap();
        assert_eq!(s.serial_number.as_deref(), Some("SN"));
        let failed: Vec<_> = s.errors.iter().map(|(n, _)| *n).collect();
        assert_eq!(
            failed,
            [
                "model_name",
                "software_version",
                "error_status",
                "panel_on_minutes"
            ]
        );
        assert!(s.to_json().contains(r#""volume":null"#));
        d.into_transport().assert_done();
    }

    #[test]
    fn a_silent_display_fails_fast() {
        let mut d = Display::new(MockTransport::new().expect_silence(cmd::STATUS, 0, &[]));
        assert!(matches!(snapshot(&mut d), Err(Error::Timeout)));
        d.into_transport().assert_done();
    }

    #[test]
    fn json_escapes() {
        let mut s = String::new();
        string(&mut s, "a\"\\\n\u{1}");
        assert_eq!(s, r#""a\"\\\n\u0001""#);
        assert_eq!(Object::default().finish(), "{}");
    }
}
