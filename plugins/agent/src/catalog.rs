pub const PLUGINS: [(&str, &str); 15] = [
    ("presets", "Presets"),
    ("easy-build", "Ezbuilder"),
    ("buildkit", "BuildKit"),
    ("robosort", "Robosort"),
    ("furni-price", "Furni price"),
    ("market-watch", "Marketplace alert"),
    ("trade-calculator", "Trade calculator"),
    ("trax-machine", "Trax Machine"),
    ("macros", "Macros and clicks"),
    ("energy-saver", "Energy saver"),
    ("hplus", "HPlus"),
    ("message-logger", "Message Logger"),
    ("word-alert", "Word alert"),
    ("easy-interaction", "Easy Interaction"),
    ("friend-folders", "Friend folders"),
];

pub fn name_of(id: &str) -> Option<&'static str> {
    PLUGINS.iter().find(|(known, _)| *known == id).map(|(_, name)| *name)
}
