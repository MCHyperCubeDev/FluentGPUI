//! State shared by Frame, selectors, tab strips and pagers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame<T> {
    back: Vec<T>,
    current: Option<T>,
    forward: Vec<T>,
}
impl<T> Frame<T> {
    pub fn current(&self) -> Option<&T> {
        self.current.as_ref()
    }
    pub fn can_go_back(&self) -> bool {
        !self.back.is_empty()
    }
    pub fn can_go_forward(&self) -> bool {
        !self.forward.is_empty()
    }
    pub fn navigate(&mut self, page: T) {
        if let Some(previous) = self.current.replace(page) {
            self.back.push(previous);
        }
        self.forward.clear();
    }
    pub fn go_back(&mut self) -> bool {
        let Some(page) = self.back.pop() else {
            return false;
        };
        if let Some(previous) = self.current.replace(page) {
            self.forward.push(previous);
        }
        true
    }
    pub fn go_forward(&mut self) -> bool {
        let Some(page) = self.forward.pop() else {
            return false;
        };
        if let Some(previous) = self.current.replace(page) {
            self.back.push(previous);
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pager {
    count: usize,
    index: usize,
}
impl Pager {
    pub fn new(count: usize) -> Self {
        Self { count, index: 0 }
    }
    pub fn count(&self) -> usize {
        self.count
    }
    pub fn index(&self) -> Option<usize> {
        (self.count > 0).then_some(self.index)
    }
    pub fn set_count(&mut self, count: usize) {
        self.count = count;
        self.index = self.index.min(count.saturating_sub(1));
    }
    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.count {
            return false;
        }
        self.index = index;
        true
    }
    pub fn next_page(&mut self) -> bool {
        self.select(self.index.saturating_add(1))
    }
    pub fn previous_page(&mut self) -> bool {
        self.index.checked_sub(1).is_some_and(|i| self.select(i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_branch_discards_forward_history() {
        let mut frame = Frame::<&str>::default();
        frame.navigate("home");
        frame.navigate("settings");
        frame.navigate("about");
        assert!(frame.go_back());
        assert_eq!(frame.current(), Some(&"settings"));
        assert!(frame.go_forward());
        assert!(frame.go_back());
        frame.navigate("help");
        assert!(!frame.can_go_forward());
        assert!(frame.go_back());
        assert_eq!(frame.current(), Some(&"settings"));
    }
    #[test]
    fn pager_handles_empty_and_shrinking_data() {
        let mut pager = Pager::new(0);
        assert_eq!(pager.index(), None);
        assert!(!pager.next_page());
        assert!(!pager.previous_page());
        pager.set_count(5);
        assert!(pager.select(4));
        pager.set_count(2);
        assert_eq!(pager.index(), Some(1));
        assert!(!pager.next_page());
        pager.set_count(0);
        assert_eq!(pager.index(), None);
    }
}
