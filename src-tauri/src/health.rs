use crate::db;
use crate::error::AppResult;
use crate::models::{DomainItem, HealthProbeResult, PaymentItem, ProjectHealthResult};
use crate::ssh;
use rusqlite::Connection;
use std::time::{Duration, Instant};
use time::format_description::well_known::Rfc3339;
use time::{Date, Month, OffsetDateTime};

const HEALTH_TIMEOUT: Duration = Duration::from_secs(5);
const SSL_WARNING_DAYS: i32 = 30;
const PAYMENT_WARNING_DAYS: i32 = 14;

pub fn run_project_check(conn: &Connection, project_id: &str) -> AppResult<ProjectHealthResult> {
    let project = db::get_project(conn, project_id)?
        .ok_or_else(|| crate::error::AppError::not_found("project", project_id))?;
    let server = db::get_server(conn, &project.server_id)?
        .ok_or_else(|| crate::error::AppError::not_found("server", &project.server_id))?;
    let domains = db::list_domains_for_project(conn, &project.id)?;
    let payments = db::list_payments_for_project(conn, &project.id, &project.server_id)?;
    let checked_at = now_rfc3339()?;
    let http = match project.health_url.as_deref().and_then(non_empty_ref) {
        Some(url) => tauri::async_runtime::block_on(check_http(url)),
        None => skipped("http", "No health URL is configured"),
    };
    let ssh_check = ssh::test_connection(conn, Some(server.id.clone()), None)?;
    let ssh = HealthProbeResult {
        name: "ssh".to_string(),
        status: if ssh_check.reachable && ssh_check.authenticated {
            "ok".to_string()
        } else {
            "down".to_string()
        },
        message: ssh_check.message,
        checked: true,
        status_code: None,
        duration_ms: None,
    };
    let today = OffsetDateTime::now_utc().date();
    let ssl = check_ssl(&domains, project.health_url.as_deref(), today);
    let payment = check_payment(&payments, today);
    let status = aggregate_status(&http, &ssh, &ssl, &payment);
    let summary = summary_for(&status, &http, &ssh, &ssl, &payment);
    let result = ProjectHealthResult {
        project_id: project.id,
        status,
        summary,
        http,
        ssh,
        ssl,
        payment,
        checked_at,
    };

    db::save_project_health_result(conn, &result)?;

    Ok(result)
}

pub fn run_all_checks(conn: &Connection) -> AppResult<Vec<ProjectHealthResult>> {
    let projects = db::list_projects(conn, Default::default())?;
    let mut results = Vec::with_capacity(projects.len());

    for project in projects {
        results.push(run_project_check(conn, &project.id)?);
    }

    Ok(results)
}

pub fn latest(conn: &Connection, project_id: &str) -> AppResult<Option<ProjectHealthResult>> {
    db::get_project_health_result(conn, project_id)
}

async fn check_http(url: &str) -> HealthProbeResult {
    let started_at = Instant::now();
    let client = match reqwest::Client::builder().timeout(HEALTH_TIMEOUT).build() {
        Ok(client) => client,
        Err(error) => {
            return HealthProbeResult {
                name: "http".to_string(),
                status: "down".to_string(),
                message: format!("HTTP client setup failed: {error}"),
                checked: true,
                status_code: None,
                duration_ms: None,
            };
        }
    };

    match client.get(url).send().await {
        Ok(response) => {
            let status_code = response.status().as_u16();
            HealthProbeResult {
                name: "http".to_string(),
                status: if response.status().is_success() {
                    "ok".to_string()
                } else {
                    "down".to_string()
                },
                message: format!("HTTP health endpoint returned {status_code}"),
                checked: true,
                status_code: Some(status_code),
                duration_ms: Some(started_at.elapsed().as_millis()),
            }
        }
        Err(error) => HealthProbeResult {
            name: "http".to_string(),
            status: "down".to_string(),
            message: format!("HTTP health endpoint failed: {error}"),
            checked: true,
            status_code: None,
            duration_ms: Some(started_at.elapsed().as_millis()),
        },
    }
}

fn check_ssl(domains: &[DomainItem], health_url: Option<&str>, today: Date) -> HealthProbeResult {
    if domains.is_empty() {
        return match health_url.and_then(non_empty_ref) {
            Some(url) if url.starts_with("https://") => {
                skipped("ssl", "No domain records are configured")
            }
            Some(_) => skipped("ssl", "Health URL does not use HTTPS"),
            None => skipped("ssl", "No domain or HTTPS health URL is configured"),
        };
    }

    let mut nearest: Option<(&DomainItem, Date, i32)> = None;

    for domain in domains {
        let Some(expires_at) = domain.ssl_expires_at.as_deref().and_then(non_empty_ref) else {
            return HealthProbeResult {
                name: "ssl".to_string(),
                status: "warning".to_string(),
                message: format!("SSL expiry date is not set for {}", domain.hostname),
                checked: true,
                status_code: None,
                duration_ms: None,
            };
        };
        let Some(expires_at) = parse_yyyy_mm_dd(expires_at) else {
            return HealthProbeResult {
                name: "ssl".to_string(),
                status: "warning".to_string(),
                message: format!("SSL expiry date is invalid for {}", domain.hostname),
                checked: true,
                status_code: None,
                duration_ms: None,
            };
        };
        let days_left = days_between(today, expires_at);

        if nearest
            .as_ref()
            .map(|(_, _, current_days)| days_left < *current_days)
            .unwrap_or(true)
        {
            nearest = Some((domain, expires_at, days_left));
        }
    }

    match nearest {
        Some((domain, expires_at, days_left)) if days_left < 0 => HealthProbeResult {
            name: "ssl".to_string(),
            status: "warning".to_string(),
            message: format!(
                "SSL certificate for {} expired {} days ago on {}",
                domain.hostname,
                days_left.abs(),
                expires_at
            ),
            checked: true,
            status_code: None,
            duration_ms: None,
        },
        Some((domain, expires_at, days_left)) if days_left <= SSL_WARNING_DAYS => {
            HealthProbeResult {
                name: "ssl".to_string(),
                status: "warning".to_string(),
                message: format!(
                    "SSL certificate for {} expires in {} days on {}",
                    domain.hostname, days_left, expires_at
                ),
                checked: true,
                status_code: None,
                duration_ms: None,
            }
        }
        Some((domain, expires_at, days_left)) => HealthProbeResult {
            name: "ssl".to_string(),
            status: "ok".to_string(),
            message: format!(
                "Nearest SSL expiry is {} for {} in {} days",
                expires_at, domain.hostname, days_left
            ),
            checked: true,
            status_code: None,
            duration_ms: None,
        },
        None => skipped("ssl", "No domain records are configured"),
    }
}

fn check_payment(payments: &[PaymentItem], today: Date) -> HealthProbeResult {
    if payments.is_empty() {
        return skipped("payment", "No payment records are configured");
    }

    let mut nearest: Option<(&PaymentItem, Date, i32)> = None;

    for payment in payments {
        let Some(due_date) = parse_yyyy_mm_dd(&payment.due_date) else {
            return HealthProbeResult {
                name: "payment".to_string(),
                status: "warning".to_string(),
                message: format!("Payment due date is invalid for {}", payment.name),
                checked: true,
                status_code: None,
                duration_ms: None,
            };
        };
        let days_left = days_between(today, due_date);

        if nearest
            .as_ref()
            .map(|(_, _, current_days)| days_left < *current_days)
            .unwrap_or(true)
        {
            nearest = Some((payment, due_date, days_left));
        }
    }

    match nearest {
        Some((payment, due_date, days_left)) if days_left < 0 => HealthProbeResult {
            name: "payment".to_string(),
            status: "warning".to_string(),
            message: format!(
                "{} payment is overdue by {} days since {}",
                payment.name,
                days_left.abs(),
                due_date
            ),
            checked: true,
            status_code: None,
            duration_ms: None,
        },
        Some((payment, due_date, days_left)) if days_left <= PAYMENT_WARNING_DAYS => {
            HealthProbeResult {
                name: "payment".to_string(),
                status: "warning".to_string(),
                message: format!(
                    "{} payment is due in {} days on {}",
                    payment.name, days_left, due_date
                ),
                checked: true,
                status_code: None,
                duration_ms: None,
            }
        }
        Some((payment, due_date, days_left)) => HealthProbeResult {
            name: "payment".to_string(),
            status: "ok".to_string(),
            message: format!(
                "Nearest payment is {} for {} in {} days",
                due_date, payment.name, days_left
            ),
            checked: true,
            status_code: None,
            duration_ms: None,
        },
        None => skipped("payment", "No payment records are configured"),
    }
}

fn aggregate_status(
    http: &HealthProbeResult,
    ssh: &HealthProbeResult,
    ssl: &HealthProbeResult,
    payment: &HealthProbeResult,
) -> String {
    if ssh.checked && ssh.status != "ok" {
        return "ssh_unreachable".to_string();
    }

    if http.checked && http.status != "ok" {
        return "down".to_string();
    }

    if payment.checked && payment.status == "warning" {
        return "payment_due".to_string();
    }

    if ssl.checked && ssl.status == "warning" {
        return "ssl_expiring".to_string();
    }

    if [http, ssh, ssl, payment]
        .iter()
        .any(|probe| probe.checked && probe.status == "ok")
    {
        "ok".to_string()
    } else {
        "unknown".to_string()
    }
}

fn summary_for(
    status: &str,
    http: &HealthProbeResult,
    ssh: &HealthProbeResult,
    ssl: &HealthProbeResult,
    payment: &HealthProbeResult,
) -> String {
    match status {
        "ok" => "HTTP and SSH checks passed".to_string(),
        "ssh_unreachable" => ssh.message.clone(),
        "down" => http.message.clone(),
        "payment_due" => payment.message.clone(),
        "ssl_expiring" => ssl.message.clone(),
        _ => "No actionable checks have run yet".to_string(),
    }
}

fn skipped(name: &str, message: &str) -> HealthProbeResult {
    HealthProbeResult {
        name: name.to_string(),
        status: "skipped".to_string(),
        message: message.to_string(),
        checked: false,
        status_code: None,
        duration_ms: None,
    }
}

fn non_empty_ref(value: &str) -> Option<&str> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
}

fn parse_yyyy_mm_dd(value: &str) -> Option<Date> {
    let mut parts = value.trim().split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u8>().ok()?;
    let day = parts.next()?.parse::<u8>().ok()?;

    if parts.next().is_some() {
        return None;
    }

    Date::from_calendar_date(year, Month::try_from(month).ok()?, day).ok()
}

fn days_between(start: Date, end: Date) -> i32 {
    end.to_julian_day() - start.to_julian_day()
}

fn now_rfc3339() -> AppResult<String> {
    Ok(OffsetDateTime::now_utc().format(&Rfc3339)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn probe(name: &str, status: &str, checked: bool) -> HealthProbeResult {
        HealthProbeResult {
            name: name.to_string(),
            status: status.to_string(),
            message: String::new(),
            checked,
            status_code: None,
            duration_ms: None,
        }
    }

    fn date(value: &str) -> Date {
        parse_yyyy_mm_dd(value).expect("test date parses")
    }

    #[test]
    fn aggregate_prioritizes_ssh_before_http() {
        let status = aggregate_status(
            &probe("http", "down", true),
            &probe("ssh", "down", true),
            &probe("ssl", "skipped", false),
            &probe("payment", "skipped", false),
        );

        assert_eq!(status, "ssh_unreachable");
    }

    #[test]
    fn aggregate_marks_http_failure_as_down() {
        let status = aggregate_status(
            &probe("http", "down", true),
            &probe("ssh", "ok", true),
            &probe("ssl", "skipped", false),
            &probe("payment", "skipped", false),
        );

        assert_eq!(status, "down");
    }

    #[test]
    fn aggregate_prefers_payment_warning_before_ssl_warning() {
        let status = aggregate_status(
            &probe("http", "ok", true),
            &probe("ssh", "ok", true),
            &probe("ssl", "warning", true),
            &probe("payment", "warning", true),
        );

        assert_eq!(status, "payment_due");
    }

    #[test]
    fn aggregate_returns_unknown_until_any_actionable_probe_passes() {
        let status = aggregate_status(
            &probe("http", "skipped", false),
            &probe("ssh", "skipped", false),
            &probe("ssl", "skipped", false),
            &probe("payment", "skipped", false),
        );

        assert_eq!(status, "unknown");

        let status = aggregate_status(
            &probe("http", "ok", true),
            &probe("ssh", "skipped", false),
            &probe("ssl", "skipped", false),
            &probe("payment", "skipped", false),
        );

        assert_eq!(status, "ok");
    }

    #[test]
    fn payment_check_warns_for_due_soon_items() {
        let payments = vec![PaymentItem {
            id: "pay".to_string(),
            project_id: Some("project".to_string()),
            server_id: None,
            name: "Hosting".to_string(),
            item_type: "hosting".to_string(),
            due_date: "2026-06-09".to_string(),
            amount: None,
            currency: None,
            provider: None,
            notes: None,
        }];
        let result = check_payment(&payments, date("2026-06-07"));

        assert_eq!(result.status, "warning");
        assert!(result.message.contains("due in 2 days"));
    }

    #[test]
    fn ssl_check_warns_for_expiring_certificates() {
        let domains = vec![DomainItem {
            id: "dom".to_string(),
            project_id: "project".to_string(),
            hostname: "example.test".to_string(),
            ssl_expires_at: Some("2026-06-17".to_string()),
            registrar: None,
            payment_item_id: None,
        }];
        let result = check_ssl(
            &domains,
            Some("https://example.test/health"),
            date("2026-06-07"),
        );

        assert_eq!(result.status, "warning");
        assert!(result.message.contains("expires in 10 days"));
    }
}
