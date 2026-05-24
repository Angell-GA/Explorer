use std::{io, fs};
use std::path::PathBuf;

const WINDOW_SIZE: usize = 12;

pub struct Directory {
    pub path: PathBuf, 
    content: Vec<PathBuf>,
    index: usize,
    window_start: usize,
    window_end: usize,
    show_hidden: bool
}

impl Directory {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            content: Vec::new(),
            index: 0,
            window_start: 0,
            window_end: WINDOW_SIZE,
            show_hidden: true
        }
    }

    pub fn read_content(&mut self) -> io::Result<()> {
        let mut new_content = Vec::new();
        for possible_entry in fs::read_dir(&self.path)? {
            if let Ok(entry) = possible_entry {
                let new_path = entry.path();
                if !self.show_hidden && new_path.file_name().unwrap().to_string_lossy().starts_with(".") {
                    continue;
                }
                new_content.push(new_path);
            }
        }
        self.content = new_content;
        Ok(())
    }

    fn reset_window(&mut self) {
        self.index = 0;
        self.window_start = 0;
        self.window_end = WINDOW_SIZE;
    }

    pub fn go_up(&mut self) -> bool {
        self.reset_window();
        self.path.pop()
    }

    pub fn go_down(&mut self) -> bool {
        if self.index < self.content.len() && self.content[self.index].is_dir() {
            self.path = self.content[self.index].clone();
            self.reset_window();
            true
        }
        else {
            false
        }
    }

    pub fn scroll_up(&mut self) {
        if self.index > 0 {
            self.index -= 1;
            if self.index < self.window_start {
                self.window_start -= 1;
                self.window_end -= 1;
            }
        }
    }

    pub fn scroll_down(&mut self) {
        if self.index < self.content.len() - 1 {
            self.index += 1;
            if self.index >= self.window_end {
                self.window_start += 1;
                self.window_end += 1;
            }
        }
    }

    pub fn get_window_content(&self) -> Vec<PathBuf> {
        let mut result = Vec::new();
        for i in self.window_start..self.window_end {
            if i < self.content.len() {
                result.push(self.content[i].clone());
            }
        }
        result
    }

    pub fn switch_hidden(&mut self) {
        self.show_hidden = !self.show_hidden;
        if self.read_content().is_ok() {
            self.reset_window();
        }
    }

    pub fn is_before_window(&self) -> bool {
        if self.window_start > 0 {
            true
        }
        else {
            false
        }
    }

    pub fn is_after_window(&self) -> bool {
        if self.window_end < self.content.len() {
            true
        }
        else {
            false
        }
    }

    pub fn get_cursor(&self) -> usize {
        self.index - self.window_start
    }

    pub fn get_current_item(&self) -> PathBuf {
        if self.content.is_empty() {
            return self.path.clone();
        }
        let mut result = self.path.clone();
        result.push(self.content[self.index].clone());
        result
    }
}