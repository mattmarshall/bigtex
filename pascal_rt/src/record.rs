//! Fields of a record that is an array of bytes: it has variants that share memory, and
//! none of them covers it. The byte order is fixed so that format files are portable.

use std::mem::size_of;
use crate::Item;

macro_rules! ints {
    ($($get:ident $put:ident $t:ty),*) => { $(
        #[inline]
        pub fn $get(b: &[u8], at: usize) -> i32 {
            <$t>::load(&b[at..at + size_of::<$t>()]).into()
        }
        #[inline]
        pub fn $put(b: &mut [u8], at: usize, v: i32) {
            (v as $t).save(&mut b[at..at + size_of::<$t>()]);
        }
    )* };
}
ints!(get_u8 put_u8 u8, get_u16 put_u16 u16, get_i16 put_i16 i16, get_i32 put_i32 i32);

#[inline]
pub fn get_f64(b: &[u8], at: usize) -> f64 {
    f64::load(&b[at..at + 8])
}
#[inline]
pub fn put_f64(b: &mut [u8], at: usize, v: f64) {
    v.save(&mut b[at..at + 8]);
}
/// `short_real`: 32 bits in the record, a `real` everywhere else.
#[inline]
pub fn get_f32(b: &[u8], at: usize) -> f64 {
    f32::load(&b[at..at + 4]).into()
}
#[inline]
pub fn put_f32(b: &mut [u8], at: usize, v: f64) {
    (v as f32).save(&mut b[at..at + 4]);
}
#[inline]
pub fn get_bool(b: &[u8], at: usize) -> bool {
    b[at] != 0
}
#[inline]
pub fn put_bool(b: &mut [u8], at: usize, v: bool) {
    b[at] = v.into();
}
#[inline]
pub fn get_char(b: &[u8], at: usize) -> u8 {
    b[at]
}
#[inline]
pub fn put_char(b: &mut [u8], at: usize, v: u8) {
    b[at] = v;
}
#[inline]
pub fn get_item<T: Item>(b: &[u8], at: usize) -> T {
    T::load(&b[at..at + T::size()])
}
#[inline]
pub fn put_item<T: Item>(b: &mut [u8], at: usize, v: &T) {
    v.save(&mut b[at..at + T::size()]);
}

/// The `N` bytes of a record.
#[inline]
pub fn bytes<const N: usize>(b: &[u8]) -> [u8; N] {
    b.try_into().expect("record size")
}
