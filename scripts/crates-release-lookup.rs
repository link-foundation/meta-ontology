use serde::Deserialize;
use std::time::Duration;

const API: &str = "https://crates.io/api/v1/crates";

#[derive(Deserialize)]
struct CrateVersions {
    versions: Vec<Version>,
}

#[derive(Deserialize)]
struct PublishedVersion {
    version: Version,
}

#[derive(Deserialize)]
struct Version {
    num: String,
    #[serde(default)]
    yanked: bool,
}

fn lookup<T: serde::de::DeserializeOwned>(url: &str) -> Result<Option<T>, String> {
    let response = ureq::get(url)
        .set(
            "User-Agent",
            "meta-ontology-release (https://github.com/link-foundation/meta-ontology)",
        )
        .timeout(Duration::from_secs(15))
        .call();
    match response {
        Ok(response) if response.status() == 200 => {
            let body = response.into_string().map_err(|error| error.to_string())?;
            serde_json::from_str(&body)
                .map(Some)
                .map_err(|error| format!("Invalid crates.io response for {url}: {error}"))
        }
        Err(ureq::Error::Status(404, _)) => Ok(None),
        Ok(response) | Err(ureq::Error::Status(_, response)) => Err(format!(
            "Cannot verify crates.io state for {url}: HTTP {}",
            response.status()
        )),
        Err(error) => Err(format!("Cannot verify crates.io state for {url}: {error}")),
    }
}

pub fn version_exists(crate_name: &str, version: &str) -> Result<bool, String> {
    let url = format!("{API}/{crate_name}/{version}");
    match lookup::<PublishedVersion>(&url)? {
        Some(entry) if entry.version.num == version => Ok(true),
        Some(_) => Err(format!("crates.io returned a different version for {url}")),
        None => Ok(false),
    }
}

pub fn max_published_version(
    crate_name: &str,
) -> Result<Option<((u32, u32, u32), String)>, String> {
    let url = format!("{API}/{crate_name}");
    let Some(crate_versions) = lookup::<CrateVersions>(&url)? else {
        return Ok(None);
    };
    crate_versions
        .versions
        .into_iter()
        .filter(|v| !v.yanked)
        .map(|v| {
            let bare = v.num.split(['-', '+']).next().unwrap_or(&v.num);
            let parts: Vec<_> = bare
                .split('.')
                .map(str::parse::<u32>)
                .collect::<Result<_, _>>()
                .map_err(|_| format!("Invalid crates.io version {}", v.num))?;
            match parts.as_slice() {
                [major, minor, patch] => Ok(((*major, *minor, *patch), v.num)),
                _ => Err(format!("Invalid crates.io version {}", v.num)),
            }
        })
        .try_fold(None, |max, entry| {
            let entry = entry?;
            Ok(std::cmp::max(max, Some(entry)))
        })
}

pub fn require<T>(result: Result<T, String>) -> T {
    result.unwrap_or_else(|error| {
        eprintln!("::error::{error}");
        std::process::exit(1);
    })
}
