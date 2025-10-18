use std::error::Error;

/// Asynchronously fetches the content of a web page.
///
/// # Arguments
/// * `url` - The URL of the web page to download.
///
/// # Returns
/// A `Result` containing the page content as a `String` if successful,
/// or a `Box<dyn Error>` on failure.
async fn fetch_web_content(url: &str) -> Result<String, Box<dyn Error>> {
    // Send an asynchronous GET request to the URL.
    let response = reqwest::get(url).await?;

    // Check if the request was successful (status code 2xx).
    if !response.status().is_success() {
        let err_msg = format!("Request failed with status: {}", response.status());
        return Err(err_msg.into());
    }

    // Read the response body as a string.
    let content = response.text().await?;

    Ok(content)
}

#[tokio::main]
async fn main() {
    let url_to_fetch = "https://www.rust-lang.org";

    println!("Attempting to download content from: {}", url_to_fetch);

    // Call our asynchronous function and wait for it to complete.
    match fetch_web_content(url_to_fetch).await {
        Ok(content) => {
            println!("\n--- Successfully fetched content ---");
            // Print the first 200 characters for brevity.
            if content.len() > 200 {
                println!("{}\n...", &content[..200]);
            } else {
                println!("{}", content);
            }
        }
        Err(e) => {
            println!("\n--- An error occurred ---");
            println!("Error: {}", e);
        }
    }
}
