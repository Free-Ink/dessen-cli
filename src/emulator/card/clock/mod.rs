//! The clock files are stamped with: always 1980-01-01 00:00:00, the
//! earliest time FAT holds, as mksd.py pins it (`SOURCE_DATE_EPOCH=315532800`),
//! so the same files make the same card.

use fatfs::{Date, DateTime, Time, TimeProvider};

#[derive(Clone, Copy, Debug, Default)]
pub struct FixedClock;

impl TimeProvider for FixedClock {
    fn get_current_date(&self) -> Date {
        Date::new(1980, 1, 1)
    }

    fn get_current_date_time(&self) -> DateTime {
        DateTime::new(self.get_current_date(), Time::new(0, 0, 0, 0))
    }
}

#[cfg(test)]
mod tests;
