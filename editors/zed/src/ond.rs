use zed_extension_api as zed;

struct Ond;

impl zed::Extension for Ond {
    fn new() -> Self {
        Self
    }
}

zed::register_extension!(Ond);
