fn main() {
    // Compile Slint UI
    slint_build::compile("src/ui/app.slint").expect("Failed to compile Slint UI");
}
