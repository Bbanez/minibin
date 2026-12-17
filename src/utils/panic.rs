pub fn panic_on_error<T, E: std::fmt::Debug>(
    result: Result<T, E>,
    error_message: Option<impl AsRef<str>>,
) -> T {
    match result {
        Ok(value) => value,
        Err(error) => {
            if let Some(msg) = error_message {
                panic!("{}: {:?}", msg.as_ref(), error);
            } else {
                panic!("Error: {:?}", error);
            }
        }
    }
}
