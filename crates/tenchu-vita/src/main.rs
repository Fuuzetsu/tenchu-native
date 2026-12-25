#[cfg(target_os = "vita")]
mod platform;

#[cfg(target_os = "vita")]
fn main() {
    platform::run();
}

#[cfg(not(target_os = "vita"))]
fn main() {
    eprintln!("Build the PlayStation Vita package with nix build .#vita");
}
