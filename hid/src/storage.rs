const PAGE_WIDTH: usize = 256 / usize::BITS as usize;
type Page = [usize; PAGE_WIDTH];

trait Value {
    fn page_key(&self) -> u32;
    fn page_byte(&self) -> usize;
    fn page_bit(&self) -> usize;
}
impl Value for u32 {
    fn page_key(&self) -> u32 {
        self & !0xFF
    }

    fn page_byte(&self) -> usize {
        let high_bit_count = PAGE_WIDTH.ilog2();
        ((self & 0xFF) >> (8 - high_bit_count)) as usize
    }

    fn page_bit(&self) -> usize {
        let low_bit_count = 8 - PAGE_WIDTH.ilog2();
        *self as usize & (2usize.pow(low_bit_count) - 1)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Key {
    pub prefix: u32,
    pub report: u32,
}

impl Key {
    pub fn new(address: u32, report: u32) -> Self {
        Self {
            prefix: address.page_key(),
            report,
        }
    }
}

/// Sparse bit storage.
#[derive(Clone, Debug)]
struct Storage<const PAGE_COUNT: usize> {
    pages: [Page; PAGE_COUNT],
    map: [Key; PAGE_COUNT],
    page_count: usize,
}

impl<const PAGE_COUNT: usize> Storage<PAGE_COUNT> {
    pub fn set(&mut self, address: u32, report: u32, value: bool) {
        let page = self.get_page(address, report).unwrap();
        let byte = &mut page[address.page_byte()];
        if value {
            *byte |= 1 << address.page_bit();
        } else {
            *byte ^= *byte & (1 << address.page_bit());
        }
    }

    pub fn get(&mut self, address: u32, report: u32) -> bool {
        let page = self.get_page(address, report).unwrap();
        let byte = &mut page[address.page_byte()];
        (*byte & (1 << address.page_bit())) != 0
    }

    fn get_page(&mut self, address: u32, report: u32) -> Option<&mut Page> {
        let page_key = Key::new(address, report);
        let i = self
            .map
            .iter()
            .enumerate()
            .find(|&(_, key)| *key == page_key)
            .map(|(i, _)| i)
            .or_else(|| self.allocate_page(page_key))?;
        Some(&mut self.pages[i])
    }

    fn allocate_page(&mut self, key: Key) -> Option<usize> {
        if self.page_count >= self.pages.len() {
            // Ran out of pages to allocate.
            return None;
        }

        let i = self.page_count;
        self.map[i] = key;
        self.page_count += 1;
        Some(i)
    }
}

impl<const PAGE_COUNT: usize> Default for Storage<PAGE_COUNT> {
    fn default() -> Self {
        Self {
            pages: [[0; PAGE_WIDTH]; PAGE_COUNT],
            map: [Key::default(); PAGE_COUNT],
            page_count: 0,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn it_works_0xabcd() {
        let mut storage = Storage::<8>::default();

        storage.set(0xABCD, 0, true);

        assert_eq!(storage.page_count, 1);
        assert_eq!(
            storage.map[0],
            Key {
                prefix: 0xAB00,
                report: 0
            }
        );
        assert_eq!(
            storage.pages[0],
            [0x0, 0x0, 0x0, 1 << (0xCD - (usize::BITS as usize * 3))]
        );
    }

    #[test]
    fn it_works_0x1234() {
        let mut storage = Storage::<8>::default();

        storage.set(0x1234, 0, true);

        assert_eq!(storage.page_count, 1);
        assert_eq!(
            storage.map[0],
            Key {
                prefix: 0x1200,
                report: 0
            }
        );
        assert_eq!(storage.pages[0], [1 << 0x34, 0x0, 0x0, 0x0]);
    }

    #[test]
    fn reuse_pages() {
        let mut storage = Storage::<8>::default();

        storage.set(0x1234, 0, true);
        storage.set(0x12ab, 0, true);

        assert_eq!(storage.page_count, 1);
        assert_eq!(
            storage.map[0],
            Key {
                prefix: 0x1200,
                report: 0
            }
        );
        assert_eq!(storage.pages[0], [1 << 0x34, 0x00, 1 << 0x2B, 0x00]);
    }
}
