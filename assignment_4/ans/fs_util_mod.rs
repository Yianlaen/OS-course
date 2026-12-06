use alloc::{collections::VecDeque, string::String, sync::Arc, vec::Vec};

use crate::error::{Errno, Error, Result};
use crate::fs::{FileLike, Inode, InodeType};

pub struct FileInode {
    inode: Arc<dyn Inode>,
}

impl FileInode {
    pub fn new(inode: Arc<dyn Inode>) -> Self {
        Self { inode }
    }
}

impl FileLike for FileInode {
    fn read(&self, writer: ostd::mm::VmWriter) -> crate::error::Result<usize> {
        self.inode.read_at(0, writer)
    }

    fn write(&self, reader: ostd::mm::VmReader) -> crate::error::Result<usize> {
        self.inode.write_at(0, reader)
    }
}

#[derive(Debug)]
pub struct PathString {
    components: VecDeque<String>,
}

impl PathString {
    pub fn new(path: String) -> Self {
        Self {
            components: path
                .split('/')
                .filter(|s| !s.is_empty())
                .map(String::from)
                .collect(),
        }
    }

    pub fn lookup(&mut self, root: &dyn Inode) -> Result<Arc<dyn Inode>> {
        self.resolve(root, None)
    }

    pub fn create(&mut self, root: &dyn Inode, kind: InodeType) -> Result<Arc<dyn Inode>> {
        self.resolve(root, Some(kind))
    }

    fn resolve(&mut self, root: &dyn Inode, create: Option<InodeType>) -> Result<Arc<dyn Inode>> {
        const MAX_SYMLINKS: usize = 40;
        if self.is_empty() {
            return Err(Error::new(Errno::ENOENT));
        }
        let mut ancestors: Vec<Arc<dyn Inode>> = Vec::new();
        let mut followed = 0;
        while let Some(name) = self.next() {
            let parent = ancestors.last().map(Arc::as_ref).unwrap_or(root);
            if parent.typ() != InodeType::Directory {
                return Err(Error::new(Errno::ENOTDIR));
            }
            if name == "." {
                continue;
            }
            if name == ".." {
                ancestors.pop();
                continue;
            }

            let node = match (self.is_empty(), create) {
                (true, Some(InodeType::File)) => parent.create(&name, InodeType::File)?,
                (true, Some(kind)) => return parent.create(&name, kind),
                _ => parent.lookup(&name)?,
            };
            if node.typ() != InodeType::SymbolLink {
                ancestors.push(node);
                continue;
            }

            if followed == MAX_SYMLINKS {
                return Err(Error::new(Errno::ELOOP));
            }
            followed += 1;
            let target = node.read_link()?;
            if target.is_empty() {
                return Err(Error::new(Errno::ENOENT));
            }
            if target.starts_with('/') {
                ancestors.clear();
            }
            // Prepend the target, preserving the suffix after the link.
            for part in target.rsplit('/').filter(|s| !s.is_empty()) {
                self.components.push_front(String::from(part));
            }
        }

        // Both syscall entry points start at the mounted root. A link to "/"
        // or a path ending in ".." can finish there without a child inode.
        let node = ancestors
            .pop()
            .or_else(|| crate::fs::ROOT.get().map(|fs| fs.root_inode()))
            .ok_or_else(|| Error::new(Errno::ENOENT))?;
        match create {
            Some(InodeType::File) if node.typ() == InodeType::Directory => {
                Err(Error::new(Errno::EISDIR))
            }
            // Exclusive creation already returned above unless the name was "." or "..".
            Some(InodeType::Directory | InodeType::SymbolLink) => Err(Error::new(Errno::EEXIST)),
            _ => Ok(node),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
    }

    pub fn peek(&self) -> Option<String> {
        self.components.front().cloned()
    }
}

impl Iterator for PathString {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        self.components.pop_front()
    }
}

impl From<String> for PathString {
    fn from(s: String) -> Self {
        PathString::new(s)
    }
}
