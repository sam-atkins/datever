fn main() {
    if let Err(e) = datever::get_args().and_then(datever::run) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
