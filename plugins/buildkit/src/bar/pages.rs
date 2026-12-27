use plugins::prelude::*;

const MOST_PAGES: usize = 9;

/// The furni of a slot.
#[saved]
pub struct Entry {
    pub class: String,
    pub name: String,
    pub is_lent: bool,
    /// How it is placed.
    pub look: FurniLook,
}

#[saved]
struct Page {
    name: String,
    slots: Vec<Option<Entry>>,
}

/// The pages of the bar, and the one that is open.
#[saved]
pub struct Pages {
    all: Vec<Page>,
    open: usize,
}

impl Page {
    fn is_empty(&self) -> bool {
        self.name.is_empty() && self.slots.iter().all(Option::is_none)
    }
}

impl Pages {
    pub const SLOTS: usize = 9;

    fn page(&mut self) -> &mut Page {
        if self.all.len() <= self.open {
            self.all.resize_with(self.open + 1, Page::default);
        }
        &mut self.all[self.open]
    }

    /// The name the player gave to the open page.
    pub fn name(&self) -> Option<&str> {
        self.all.get(self.open).map(|page| page.name.as_str()).filter(|name| !name.is_empty())
    }

    pub fn number(&self) -> usize {
        self.open + 1
    }

    pub fn count(&self) -> usize {
        self.all.len().max(1)
    }

    pub fn rename(&mut self, name: String) {
        self.page().name = name;
    }

    /// Whether the next page is a new one.
    pub fn grows(&self) -> bool {
        self.number() == self.count() && self.count() < MOST_PAGES
    }

    pub fn next(&mut self) {
        if self.grows() {
            self.page();
            self.all.push(Page::default());
        }
        self.open = self.number() % self.count();
    }

    /// Goes back, and forgets the page it leaves when it was the last one and had nothing.
    pub fn back(&mut self) {
        let is_unused = self.all.len() > 1 && self.number() == self.count() && self.all[self.open].is_empty();
        if is_unused {
            self.all.pop();
        }
        self.open = self.open.checked_sub(1).unwrap_or(self.count() - 1);
    }

    pub fn entry(&self, slot: usize) -> Option<&Entry> {
        self.all.get(self.open)?.slots.get(slot)?.as_ref()
    }

    pub fn entry_mut(&mut self, slot: usize) -> Option<&mut Entry> {
        self.all.get_mut(self.open)?.slots.get_mut(slot)?.as_mut()
    }

    pub fn free(&self) -> Option<usize> {
        (0..Self::SLOTS).find(|&slot| self.entry(slot).is_none())
    }

    fn slots(&mut self) -> &mut Vec<Option<Entry>> {
        let slots = &mut self.page().slots;
        slots.resize_with(Self::SLOTS, || None);
        slots
    }

    pub fn put(&mut self, slot: usize, entry: Entry) {
        self.slots()[slot] = Some(entry);
    }

    pub fn clear(&mut self, slot: usize) {
        self.slots()[slot] = None;
    }

    pub fn swap(&mut self, one: usize, other: usize) {
        self.slots().swap(one, other);
    }
}
