impl !Send for X {}
unsafe impl<T: Copy> Send for X<T> where T: Sync {}
