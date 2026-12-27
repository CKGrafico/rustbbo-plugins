mod bar;
mod furni;

use plugins::prelude::*;

use bar::QuickBar;
use furni::FurniInfo;

#[plugin]
struct BuildKit {
    #[part]
    furni: FurniInfo,
    #[part]
    bar: QuickBar,
}

#[actions]
impl BuildKit {
    #[settings]
    fn options(&mut self, ui: &mut Ui) {
        self.furni.draw_options(ui);
        self.bar.draw_options(ui);
    }
}
