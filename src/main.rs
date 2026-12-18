use serde::Deserialize;
use std::{net::IpAddr, process::ExitCode, time::Duration};

#[derive(Deserialize)]
struct IpInfo {
    success: bool,
    ip: Option<IpAddr>,
    country: Option<String>,
    city: Option<String>,
    connection: Option<Connection>,
}

#[derive(Deserialize)]
struct Connection {
    isp: Option<String>,
}

async fn lookup() -> Result<IpInfo, &'static str> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "failed to initialize the HTTP client")?;
    let response = client
        .get("https://ipwho.is/")
        .send()
        .await
        .map_err(|_| "could not reach ipwho.is")?;
    if !response.status().is_success() {
        return Err("ipwho.is returned an HTTP error");
    }
    response
        .json::<IpInfo>()
        .await
        .map_err(|_| "ipwho.is returned an invalid response")
}

fn clean(value: Option<&str>) -> String {
    let text: String = value
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    if text.trim().is_empty() {
        "unknown".to_owned()
    } else {
        text
    }
}

async fn run() -> Result<(), &'static str> {
    let info = lookup().await?;
    let Some(ip) = info.ip.filter(|_| info.success) else {
        return Err("ipwho.is did not return a public IP address");
    };
    let isp = info.connection.as_ref().and_then(|c| c.isp.as_deref());
    println!("IP: {ip}");
    println!("Country: {}", clean(info.country.as_deref()));
    println!("City: {}", clean(info.city.as_deref()));
    println!("ISP: {}", clean(isp));
    Ok(())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    if let Err(error) = run().await {
        eprintln!("whoami-cli: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_provider_text() {
        assert_eq!(clean(Some("AB\x1bCD\n")), "ABCD");
        assert_eq!(clean(Some("\t ")), "unknown");
        assert_eq!(clean(None), "unknown");
    }

    #[test]
    fn parses_failure_with_no_ip() {
        let response: IpInfo = serde_json::from_str(r#"{"success":false}"#).unwrap();
        assert!(!response.success);
        assert!(response.ip.is_none());
    }
}
