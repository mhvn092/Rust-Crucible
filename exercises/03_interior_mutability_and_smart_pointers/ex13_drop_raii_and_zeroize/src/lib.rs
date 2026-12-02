//! Exercise 13: RAII `Drop` Guards & Unwind-Safe Cleanup

/// A scope guard that runs `F: FnOnce()` on drop UNLESS `dismiss(self)` is called.
pub struct ScopeGuard<F: FnOnce()> {
    func: Option<F>,
}

impl<F: FnOnce()> ScopeGuard<F> {
    pub fn new(f: F) -> Self {
        Self { func: Some(f) }
    }

    /// Disarm the guard so `f` does NOT run when dropped.
    pub fn dismiss(mut self) {
        // TODO: clear self.func so Drop does nothing
        let _ = &mut self;
        todo!()
    }
}

impl<F: FnOnce()> Drop for ScopeGuard<F> {
    fn drop(&mut self) {
        // TODO: take Option<F> and invoke if Some
        todo!()
    }
}

/// Sensitive buffer that zeroes all bytes on Drop (using volatile writes or fence).
pub struct SecretBuf {
    pub data: Vec<u8>,
}

impl Drop for SecretBuf {
    fn drop(&mut self) {
        // TODO: wipe every byte in self.data to 0 (with compiler_fence(Ordering::SeqCst))
        todo!()
    }
}
