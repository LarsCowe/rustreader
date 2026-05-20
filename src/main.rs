fn main() {
    let url = "https://tweakers.net/feeds/nieuws.xml";
    let result = ureq::get(url).call();

    match result {
        Ok(mut response) => {
            let body = response.body_mut().read_to_string().unwrap();
            let preview = body.get(..500).unwrap_or(&body);
            println!("First chars:");
            println!("{}", preview);
        }
        Err(_error) => {
            println!("Something wrent wrong: {_error}");
        }
    }
}
