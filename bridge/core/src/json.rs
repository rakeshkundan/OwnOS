//! Minimal RFC 8259 JSON string escaping and serialization helpers.

use crate::{InspectionReport, InstallPlan, RuntimeInfo};

pub fn escape_str(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn opt_str(val: Option<&str>) -> String {
    match val {
        Some(s) => escape_str(s),
        None => "null".to_string(),
    }
}

fn str_array(items: &[String]) -> String {
    let parts: Vec<String> = items.iter().map(|s| escape_str(s)).collect();
    format!("[{}]", parts.join(", "))
}

pub fn runtime_to_json(rt: &RuntimeInfo) -> String {
    let formats: Vec<String> = rt.supported_formats.iter().map(|f| f.to_string()).collect();
    let binary = rt.detected_binary.as_ref().map(|p| p.display().to_string());
    format!(
        "{{\"id\":{},\"name\":{},\"ecosystem\":{},\"supported_formats\":{},\"available\":{},\"detected_binary\":{},\"experimental\":{},\"details\":{}}}",
        escape_str(rt.id),
        escape_str(rt.name),
        escape_str(rt.ecosystem.as_str()),
        str_array(&formats),
        rt.available,
        opt_str(binary.as_deref()),
        rt.experimental,
        escape_str(&rt.details),
    )
}

pub fn report_to_json(report: &InspectionReport) -> String {
    let archs: Vec<String> = report.architectures.iter().map(|a| a.to_string()).collect();
    let path_str = report.path.display().to_string();
    format!(
        "{{\"path\":{},\"size_bytes\":{},\"format\":{},\"ecosystem\":{},\"architectures\":{},\"metadata\":{{\"display_name\":{},\"bundle_id\":{},\"executable\":{},\"min_os_version\":{},\"repo_url\":{}}},\"notes\":{}}}",
        escape_str(&path_str),
        report.size_bytes,
        escape_str(report.format.as_str()),
        escape_str(report.ecosystem.as_str()),
        str_array(&archs),
        opt_str(report.metadata.display_name.as_deref()),
        opt_str(report.metadata.bundle_id.as_deref()),
        opt_str(report.metadata.executable.as_deref()),
        opt_str(report.metadata.min_os_version.as_deref()),
        opt_str(report.metadata.repo_url.as_deref()),
        str_array(&report.notes),
    )
}

pub fn plan_to_json(plan: &InstallPlan) -> String {
    format!(
        "{{\"status\":{},\"selected_runtime\":{},\"steps\":{},\"warnings\":{},\"inspection\":{}}}",
        escape_str(plan.status.as_str()),
        opt_str(plan.selected_runtime.as_deref()),
        str_array(&plan.steps),
        str_array(&plan.warnings),
        report_to_json(&plan.report),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_control_and_quote_chars() {
        assert_eq!(escape_str("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
        assert_eq!(escape_str("\u{0007}"), "\"\\u0007\"");
    }
}
