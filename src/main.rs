fn main() -> Result<(), reqwest::Error> {
    let body = reqwest::blocking::get("https://www.google.com")?
        .text()?;
    println!("body = {:?}", body);
    Ok(())
}
