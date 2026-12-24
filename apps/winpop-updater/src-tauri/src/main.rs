fn main() {
    if std::env::args().any(|a| a == "--background-check") {
        winpop_updater_lib::cli::run_background_check();
        return;
    }
    winpop_updater_lib::run();
}
