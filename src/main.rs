use std::error::Error;
use std::fs;
use url::Url;

/// Asynchronously fetches the content of a web page and extracts the main article.
///
/// # Arguments
/// * `url_str` - The URL of the web page to download.
///
/// # Returns
/// A `Result` containing the page content as a `String` if successful,
/// or a `Box<dyn Error>` on failure.
async fn fetch_and_extract_article(url_str: &str) -> Result<String, Box<dyn Error>> {
    // Send an asynchronous GET request to the URL.
    let response = reqwest::get(url_str).await?;

    // Check if the request was successful (status code 2xx).
    if !response.status().is_success() {
        let err_msg = format!("Request failed with status: {}", response.status());
        return Err(err_msg.into());
    }

    // Read the response body as a string.
    let html_content = response.text().await?;
    let url = Url::parse(url_str)?;

    // Use readability to extract the main content.
    let product = readability::extractor::extract(&mut html_content.as_bytes(), &url).map_err(|e| e.to_string())?;

    // Convert the cleaned HTML to Markdown.
    let markdown = html2md::parse_html(&product.content);

    Ok(markdown)
}

#[tokio::main]
async fn main() {
    let url_to_fetch = "https://plato.stanford.edu/entries/logic-if/#SynSemIFFirOrdLog";
    let output_path = "download/stanford_logic.md";

    println!("Attempting to download and parse content from: {}", url_to_fetch);

    // Call our asynchronous function and wait for it to complete.
    match fetch_and_extract_article(url_to_fetch).await {
        Ok(markdown_content) => {
            println!("\n--- Successfully extracted and converted content ---");

            // Ensure the download directory exists.
            if let Err(e) = fs::create_dir_all("download") {
                println!("Could not create directory: {}", e);
                return;
            }
            
            // Save the content to a Markdown file.
            if let Err(e) = fs::write(output_path, &markdown_content) {
                println!("\n--- An error occurred while writing to file ---");
                println!("Error: {}", e);
                return;
            }
            
            println!("Content saved to: {}", output_path);

            // Print the first 200 characters for brevity.
            println!("\n--- Preview of saved markdown ---");
            if markdown_content.len() > 200 {
                println!("{}\n...", &markdown_content[..200]);
            } else {
                println!("{}", markdown_content);
            }
        }
        Err(e) => {
            println!("\n--- An error occurred ---");
            println!("Error: {}", e);
        }
    }
}
