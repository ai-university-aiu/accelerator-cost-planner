// Import the error helper - Purpose: Bad addresses are location errors
use crate::error_model::{error_model_location, Outcome};

// Derive the usual traits - Purpose: Compare and print
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// Define the platforms - Purpose: Every place a file can live
pub enum LocationPlatform {
    // Plain paths - Purpose: The open source path
    Local,
    // gs addresses - Purpose: Google Cloud Storage
    GoogleCloud,
    // s3 addresses - Purpose: Amazon Simple Storage Service
    AmazonWebServices,
    // abfss addresses - Purpose: Azure Blob Storage
    MicrosoftAzure,
}

// Derive the usual traits - Purpose: Compare and print
#[derive(Clone, Debug, PartialEq, Eq)]
// Define a split address - Purpose: Platform, container, account and path
pub struct ParsedLocation {
    // Hold the platform - Purpose: Choose the adapter
    pub platform: LocationPlatform,
    // Hold the bucket or container - Purpose: Empty for local paths
    pub container: String,
    // Hold the Azure account - Purpose: Only when the address names it
    pub account: String,
    // Hold the path - Purpose: Object name, or the whole local path
    pub path: String,
}

// Define a function called location_parse - Purpose: Split an address strictly
pub fn location_parse(text: &str) -> Outcome<ParsedLocation> {
    // List the cloud schemes - Purpose: Three forms
    let schemes = [("gs://", LocationPlatform::GoogleCloud), ("s3://", LocationPlatform::AmazonWebServices), ("abfss://", LocationPlatform::MicrosoftAzure)];
    // Find the scheme - Purpose: Decide the platform
    let Some((scheme, platform)) = schemes.into_iter().find(|(scheme, _)| text.starts_with(scheme)) else {
        // Refuse other schemes - Purpose: Never treat a web address as a file
        if text.contains("://") || text.is_empty() {
            // Report it - Purpose: Name the forms
            return Err(error_model_location(&format!("the location \"{text}\" is not a local path or a gs://, s3:// or abfss:// address")));
        }
        // Return a local path - Purpose: Used as written
        return Ok(ParsedLocation { platform: LocationPlatform::Local, container: String::new(), account: String::new(), path: text.to_string() });
    };
    // Split authority and path - Purpose: At the first slash
    let (authority, path) = text[scheme.len()..].split_once('/').unwrap_or((&text[scheme.len()..], ""));
    // Start with the plain container - Purpose: Short forms
    let (mut container, mut account) = (authority.to_string(), String::new());
    // Handle the long Azure form - Purpose: container at account host
    if platform == LocationPlatform::MicrosoftAzure && authority.contains('@') {
        // Split at the at sign - Purpose: Container then host
        let (name, host) = authority.split_once('@').unwrap_or((authority, ""));
        // Demand the standard host - Purpose: No redirection to other hosts
        let found = host.strip_suffix(".dfs.core.windows.net").filter(|found| !found.is_empty() && !found.contains('.'));
        // Keep the parts or refuse - Purpose: Never guess
        (container, account) = (name.to_string(), found.ok_or_else(|| error_model_location(&format!("the location {text} must name account.dfs.core.windows.net")))?.to_string());
    }
    // Check the container and path - Purpose: No user names, ports, traversal or empty segments
    if container.is_empty() || container.contains(['@', ':', '\\']) || path.split('/').any(|part| matches!(part, "" | "." | "..") || part.to_ascii_lowercase().contains("%2e")) {
        // Report it - Purpose: Name the address
        return Err(error_model_location(&format!("the location {text} needs a container and a plain object path")));
    }
    // Return the parts - Purpose: Hand them to the adapter
    Ok(ParsedLocation { platform, container, account, path: path.to_string() })
}
