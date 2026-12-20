//! Schedules: on/off timers, holidays, daylight saving, weekly restart,
//! automatic backlight, and the minute-precision clock of older models.
//!
//! Byte layouts follow python-samsung-mdc (`TIMER_15`, `TIMER_13`,
//! `HOLIDAY_SET`, `HOLIDAY_GET`, `DST`, `WEEKLY_RESTART`, `AUTO_LAMP`,
//! `CLOCK_M`) and the data lengths in MDC spec v15.0.

use crate::Display;
use crate::commands as cmd;
use crate::protocol::{Error, Result, unexpected};
use crate::transport::Transport;
use crate::types::{DateTime, InputSource, exact, wire_enum};

/// A day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(missing_docs)]
pub enum Weekday {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl Weekday {
    /// Sunday to Saturday.
    pub const ALL: [Self; 7] = [
        Self::Sunday,
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
    ];

    /// 0 for Sunday to 6 for Saturday, as timers and DST number them.
    #[must_use]
    pub const fn index(self) -> u8 {
        self as u8
    }

    fn from_index(index: u8) -> Option<Self> {
        Self::ALL.get(usize::from(index)).copied()
    }

    /// Bit in the weekly restart mask, which runs the other way:
    /// Sunday is bit 0, then Saturday, Friday ... Monday is bit 6.
    const fn restart_bit(self) -> u8 {
        match self {
            Self::Sunday => 0,
            other => 7 - other as u8,
        }
    }
}

/// A set of weekdays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Weekdays(u8);

impl Weekdays {
    /// No days.
    pub const NONE: Self = Self(0);
    /// Every day.
    pub const ALL: Self = Self(0x7F);

    /// The given days.
    #[must_use]
    pub fn of(days: &[Weekday]) -> Self {
        Self(days.iter().fold(0, |acc, d| acc | 1 << d.index()))
    }

    /// Whether `day` is in the set.
    #[must_use]
    pub const fn contains(self, day: Weekday) -> bool {
        self.0 & (1 << day.index()) != 0
    }

    /// The days in the set, Sunday first.
    #[must_use]
    pub fn days(self) -> Vec<Weekday> {
        Weekday::ALL
            .into_iter()
            .filter(|d| self.contains(*d))
            .collect()
    }

    /// The timer bitmask (Sunday bit 0 ... Saturday bit 6).
    #[must_use]
    pub const fn timer_mask(self) -> u8 {
        self.0
    }

    /// From a timer bitmask. Bit 7 is ignored.
    #[must_use]
    pub const fn from_timer_mask(mask: u8) -> Self {
        Self(mask & 0x7F)
    }

    fn restart_mask(self) -> u8 {
        Weekday::ALL
            .iter()
            .filter(|d| self.contains(**d))
            .fold(0, |acc, d| acc | 1 << d.restart_bit())
    }

    fn from_restart_mask(mask: u8) -> Self {
        Self::of(
            &Weekday::ALL
                .into_iter()
                .filter(|d| mask & (1 << d.restart_bit()) != 0)
                .collect::<Vec<_>>(),
        )
    }
}

/// A time of day, 24-hour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct TimeOfDay {
    /// Hour 0-23.
    pub hour: u8,
    /// Minute 0-59.
    pub minute: u8,
}

impl TimeOfDay {
    /// Validate and build.
    pub fn new(hour: u8, minute: u8) -> Result<Self> {
        if hour > 23 || minute > 59 {
            return Err(Error::InvalidArgument(format!("time {hour}:{minute:02}")));
        }
        Ok(Self { hour, minute })
    }

    /// MDC's 12-hour form: hour 1-12, minute, AM flag (1 = AM).
    pub(crate) fn pack12(self) -> [u8; 3] {
        let h = self.hour % 12;
        [
            if h == 0 { 12 } else { h },
            self.minute,
            u8::from(self.hour < 12),
        ]
    }

    pub(crate) fn parse12(d: &[u8]) -> Result<Self> {
        let [hour, minute, am] = *exact::<3>(d, "12-hour time")?;
        if hour > 12 || minute > 59 || am > 1 {
            return Err(unexpected(format!("12-hour time {hour}:{minute} am={am}")));
        }
        Ok(Self {
            hour: hour % 12 + if am == 1 { 0 } else { 12 },
            minute,
        })
    }

    fn pack24(self) -> [u8; 2] {
        [self.hour, self.minute]
    }

    fn parse24(d: &[u8]) -> Result<Self> {
        let [hour, minute] = *exact::<2>(d, "time")?;
        Self::new(hour, minute).map_err(|_| unexpected(format!("time {hour}:{minute}")))
    }
}

impl std::fmt::Display for TimeOfDay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

wire_enum! {
    /// When a timer repeats.
    TimerRepeat {
        /// Once.
        Once = 0x00 => "once",
        /// Every day.
        Everyday = 0x01 => "everyday",
        /// Monday to Friday.
        MonFri = 0x02 => "mon_fri",
        /// Monday to Saturday.
        MonSat = 0x03 => "mon_sat",
        /// Saturday and Sunday.
        SatSun = 0x04 => "sat_sun",
        /// The days in the timer's weekday set.
        Manual = 0x05 => "manual",
    }
}

wire_enum! {
    /// Whether holidays suspend a timer.
    HolidayApply {
        /// Holidays affect neither the on nor the off timer.
        None = 0x00 => "none",
        /// Holidays suspend both.
        Both = 0x01 => "both",
        /// Holidays suspend the on timer only.
        OnOnly = 0x02 => "on_only",
        /// Holidays suspend the off timer only.
        OffOnly = 0x03 => "off_only",
    }
}

/// One side (on or off) of a timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerEvent {
    /// Whether this side fires.
    pub enabled: bool,
    /// When.
    pub time: TimeOfDay,
    /// How it repeats.
    pub repeat: TimerRepeat,
    /// The days, for [`TimerRepeat::Manual`].
    pub days: Weekdays,
}

/// An on/off timer (`0xA4`-`0xA6`, `0xAB`-`0xAE`).
///
/// Newer models use a 15-byte layout with separate repeat settings for
/// the on and off events; older ones use 13 bytes with one shared
/// repeat. [`Display::timer`] reads either. [`Display::set_timer`]
/// writes the 15-byte form; use [`Display::set_timer_13`] for models
/// that refuse it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timer {
    /// Power on.
    pub on: TimerEvent,
    /// Power off.
    pub off: TimerEvent,
    /// Volume 0-100 at power on.
    pub volume: u8,
    /// Input at power on.
    pub input: InputSource,
    /// Holiday handling.
    pub holiday: HolidayApply,
    /// Whether the display sent the 13-byte layout, where `off.repeat`
    /// and `off.days` mirror `on`.
    pub short_form: bool,
}

impl Timer {
    fn parse(d: &[u8]) -> Result<Self> {
        let time = |i: usize| TimeOfDay::parse12(&d[i..i + 3]);
        match d.len() {
            15 => Ok(Self {
                on: TimerEvent {
                    time: time(0)?,
                    enabled: d[3] != 0,
                    repeat: TimerRepeat::from_value(d[8]),
                    days: Weekdays::from_timer_mask(d[9]),
                },
                off: TimerEvent {
                    time: time(4)?,
                    enabled: d[7] != 0,
                    repeat: TimerRepeat::from_value(d[10]),
                    days: Weekdays::from_timer_mask(d[11]),
                },
                volume: d[12],
                input: InputSource::from_value(d[13]),
                holiday: HolidayApply::from_value(d[14]),
                short_form: false,
            }),
            13 => {
                let repeat = TimerRepeat::from_value(d[8]);
                let days = Weekdays::from_timer_mask(d[9]);
                Ok(Self {
                    on: TimerEvent {
                        time: time(0)?,
                        enabled: d[3] != 0,
                        repeat,
                        days,
                    },
                    off: TimerEvent {
                        time: time(4)?,
                        enabled: d[7] != 0,
                        repeat,
                        days,
                    },
                    volume: d[10],
                    input: InputSource::from_value(d[11]),
                    holiday: HolidayApply::from_value(d[12]),
                    short_form: true,
                })
            }
            n => Err(unexpected(format!("timer of {n} bytes, expected 13 or 15"))),
        }
    }

    fn head(&self) -> Result<Vec<u8>> {
        if self.volume > 100 {
            return Err(Error::InvalidArgument(format!(
                "timer volume {} not in 0..=100",
                self.volume
            )));
        }
        let mut out = Vec::with_capacity(15);
        out.extend(self.on.time.pack12());
        out.push(u8::from(self.on.enabled));
        out.extend(self.off.time.pack12());
        out.push(u8::from(self.off.enabled));
        Ok(out)
    }

    fn pack15(&self) -> Result<Vec<u8>> {
        let mut out = self.head()?;
        out.extend([
            self.on.repeat.value(),
            self.on.days.timer_mask(),
            self.off.repeat.value(),
            self.off.days.timer_mask(),
            self.volume,
            self.input.value(),
            self.holiday.value(),
        ]);
        Ok(out)
    }

    fn pack13(&self) -> Result<Vec<u8>> {
        let mut out = self.head()?;
        out.extend([
            self.on.repeat.value(),
            self.on.days.timer_mask(),
            self.volume,
            self.input.value(),
            self.holiday.value(),
        ]);
        Ok(out)
    }
}

/// A holiday: a range of days on which timers are suspended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Holiday {
    /// First month 1-12.
    pub start_month: u8,
    /// First day 1-31.
    pub start_day: u8,
    /// Last month 1-12.
    pub end_month: u8,
    /// Last day 1-31.
    pub end_day: u8,
}

impl Holiday {
    fn pack(self) -> Result<[u8; 4]> {
        let ok = |m: u8, d: u8| (1..=12).contains(&m) && (1..=31).contains(&d);
        if !ok(self.start_month, self.start_day) || !ok(self.end_month, self.end_day) {
            return Err(Error::InvalidArgument(format!("holiday {self:?}")));
        }
        Ok([
            self.start_month,
            self.start_day,
            self.end_month,
            self.end_day,
        ])
    }
}

wire_enum! {
    /// Daylight saving mode.
    DstMode {
        /// Off.
        Off = 0x00 => "off",
        /// Automatic.
        Auto = 0x01 => "auto",
        /// The rule in [`Dst`].
        Manual = 0x02 => "manual",
    }
}

/// The week of the month a DST change happens in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeekOfMonth {
    /// First to fourth week, 1-4.
    Nth(u8),
    /// The last week.
    Last,
}

/// When a DST change happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DstChange {
    /// Month 1-12.
    pub month: u8,
    /// Week of the month.
    pub week: WeekOfMonth,
    /// Day of the week.
    pub weekday: Weekday,
    /// Time of day.
    pub time: TimeOfDay,
}

impl DstChange {
    fn pack(self) -> Result<[u8; 5]> {
        if !(1..=12).contains(&self.month) {
            return Err(Error::InvalidArgument(format!("DST month {}", self.month)));
        }
        let week = match self.week {
            WeekOfMonth::Nth(n @ 1..=4) => n - 1,
            WeekOfMonth::Last => 4,
            WeekOfMonth::Nth(n) => {
                return Err(Error::InvalidArgument(format!("DST week {n}")));
            }
        };
        let [h, m] = self.time.pack24();
        Ok([self.month - 1, week, self.weekday.index(), h, m])
    }

    fn parse(d: &[u8]) -> Result<Self> {
        let bad = || unexpected(format!("DST change {}", crate::protocol::hex(d)));
        let [month, week, weekday, ..] = *exact::<5>(d, "DST change")?;
        Ok(Self {
            month: if month < 12 {
                month + 1
            } else {
                return Err(bad());
            },
            week: match week {
                0..=3 => WeekOfMonth::Nth(week + 1),
                4 => WeekOfMonth::Last,
                _ => return Err(bad()),
            },
            weekday: Weekday::from_index(weekday).ok_or_else(bad)?,
            time: TimeOfDay::parse24(&d[3..5])?,
        })
    }
}

/// Daylight saving settings (`0xB6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dst {
    /// Mode.
    pub mode: DstMode,
    /// When DST starts.
    pub start: DstChange,
    /// When DST ends.
    pub end: DstChange,
    /// Offset in hours, 1 or 2.
    pub offset_hours: u8,
    /// Whether the model has a tuner (get only; ignored on set).
    pub tuner_support: bool,
}

impl Dst {
    fn pack(self) -> Result<Vec<u8>> {
        let offset = match self.offset_hours {
            1 => 0,
            2 => 1,
            n => return Err(Error::InvalidArgument(format!("DST offset {n} h"))),
        };
        let mut out = vec![self.mode.value()];
        out.extend(self.start.pack()?);
        out.extend(self.end.pack()?);
        out.push(offset);
        Ok(out)
    }

    fn parse(d: &[u8]) -> Result<Self> {
        if !(12..=13).contains(&d.len()) {
            return Err(unexpected(format!("DST of {} bytes", d.len())));
        }
        Ok(Self {
            mode: DstMode::from_value(d[0]),
            start: DstChange::parse(&d[1..6])?,
            end: DstChange::parse(&d[6..11])?,
            offset_hours: d[11] + 1,
            tuner_support: d.get(12).is_some_and(|b| *b != 0),
        })
    }
}

/// Weekly restart (`0x1B:A2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeeklyRestart {
    /// Days to restart on; none disables it.
    pub days: Weekdays,
    /// Time of the restart.
    pub time: TimeOfDay,
}

/// Automatic backlight between two times (`0x57`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoLamp {
    /// When the maximum level starts.
    pub max_time: TimeOfDay,
    /// Maximum backlight 0-100.
    pub max_level: u8,
    /// When the minimum level starts.
    pub min_time: TimeOfDay,
    /// Minimum backlight 0-100.
    pub min_level: u8,
}

impl<T: Transport> Display<T> {
    /// Read timer `n` (1-7).
    pub fn timer(&mut self, n: u8) -> Result<Timer> {
        Timer::parse(&self.get(timer_command(n)?)?)
    }

    /// Write timer `n` (1-7) in the 15-byte layout.
    pub fn set_timer(&mut self, n: u8, timer: &Timer) -> Result<()> {
        let command = timer_command(n)?;
        self.set(command, &timer.pack15()?).map(drop)
    }

    /// Write timer `n` (1-7) in the older 13-byte layout, which has one
    /// repeat setting for both events (`timer.on`'s is used).
    pub fn set_timer_13(&mut self, n: u8, timer: &Timer) -> Result<()> {
        let command = timer_command(n)?;
        self.set(command, &timer.pack13()?).map(drop)
    }

    /// The clock of models up to 2013, which has no seconds (`0xA7`).
    pub fn clock_minutes(&mut self) -> Result<DateTime> {
        let d = self.get(cmd::CLOCK_M)?;
        let d = exact::<7>(&d, "clock")?;
        let time = TimeOfDay::parse12(&[d[1], d[2], d[6]])?;
        DateTime::new(
            u16::from_be_bytes([d[4], d[5]]),
            d[3],
            d[0],
            time.hour,
            time.minute,
            0,
        )
        .map_err(|_| unexpected(format!("clock {}", crate::protocol::hex(d))))
    }

    /// Set the clock of models up to 2013 (seconds are dropped).
    pub fn set_clock_minutes(&mut self, time: DateTime) -> Result<()> {
        let [h, m, am] = TimeOfDay::new(time.hour, time.minute)?.pack12();
        let [hi, lo] = time.year.to_be_bytes();
        self.set(cmd::CLOCK_M, &[time.day, h, m, time.month, hi, lo, am])
            .map(drop)
    }

    /// Add a holiday.
    pub fn add_holiday(&mut self, holiday: Holiday) -> Result<()> {
        let mut data = vec![0x00];
        data.extend(holiday.pack()?);
        self.set(cmd::HOLIDAY_SET, &data).map(drop)
    }

    /// Delete a holiday.
    pub fn delete_holiday(&mut self, holiday: Holiday) -> Result<()> {
        let mut data = vec![0x01];
        data.extend(holiday.pack()?);
        self.set(cmd::HOLIDAY_SET, &data).map(drop)
    }

    /// Delete every holiday.
    pub fn delete_all_holidays(&mut self) -> Result<()> {
        self.set(cmd::HOLIDAY_SET, &[0x02, 0, 0, 0, 0]).map(drop)
    }

    /// How many holidays are stored.
    pub fn holiday_count(&mut self) -> Result<u8> {
        let d = self.get(cmd::HOLIDAY_GET)?;
        d.first()
            .copied()
            .ok_or_else(|| unexpected("empty holiday count"))
    }

    /// Holiday number `index` (as the display numbers them; see
    /// [`holiday_count`](Self::holiday_count)).
    pub fn holiday(&mut self, index: u8) -> Result<Holiday> {
        let d = self.exchange(cmd::HOLIDAY_GET, &[index])?;
        let [_, start_month, start_day, end_month, end_day] = *exact::<5>(&d, "holiday")?;
        Ok(Holiday {
            start_month,
            start_day,
            end_month,
            end_day,
        })
    }

    /// Daylight saving settings.
    pub fn dst(&mut self) -> Result<Dst> {
        Dst::parse(&self.get(cmd::DST)?)
    }

    /// Change the daylight saving settings.
    pub fn set_dst(&mut self, dst: &Dst) -> Result<()> {
        self.set(cmd::DST, &dst.pack()?).map(drop)
    }

    /// Weekly restart schedule.
    pub fn weekly_restart(&mut self) -> Result<WeeklyRestart> {
        let d = self.get(cmd::WEEKLY_RESTART)?;
        let [mask, hour, minute] = *exact::<3>(&d, "weekly restart")?;
        Ok(WeeklyRestart {
            days: Weekdays::from_restart_mask(mask),
            time: TimeOfDay::parse24(&[hour, minute])?,
        })
    }

    /// Change the weekly restart schedule.
    pub fn set_weekly_restart(&mut self, restart: WeeklyRestart) -> Result<()> {
        let [h, m] = restart.time.pack24();
        self.set(cmd::WEEKLY_RESTART, &[restart.days.restart_mask(), h, m])
            .map(drop)
    }

    /// Automatic backlight schedule.
    pub fn auto_lamp(&mut self) -> Result<AutoLamp> {
        let d = self.get(cmd::AUTO_LAMP)?;
        let d = exact::<8>(&d, "auto lamp")?;
        Ok(AutoLamp {
            max_time: TimeOfDay::parse12(&d[0..3])?,
            max_level: d[3],
            min_time: TimeOfDay::parse12(&d[4..7])?,
            min_level: d[7],
        })
    }

    /// Change the automatic backlight schedule. Turns manual lamp
    /// control off.
    pub fn set_auto_lamp(&mut self, lamp: AutoLamp) -> Result<()> {
        if lamp.max_level > 100 || lamp.min_level > 100 {
            return Err(Error::InvalidArgument(format!("auto lamp {lamp:?}")));
        }
        let mut data = Vec::with_capacity(8);
        data.extend(lamp.max_time.pack12());
        data.push(lamp.max_level);
        data.extend(lamp.min_time.pack12());
        data.push(lamp.min_level);
        self.set(cmd::AUTO_LAMP, &data).map(drop)
    }
}

fn timer_command(n: u8) -> Result<crate::protocol::Command> {
    cmd::TIMERS
        .get(usize::from(n).wrapping_sub(1))
        .copied()
        .ok_or_else(|| Error::InvalidArgument(format!("timer {n} not in 1..=7")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::MockTransport;

    fn run(mock: MockTransport, f: impl FnOnce(&mut Display<MockTransport>)) {
        let mut d = Display::new(mock);
        f(&mut d);
        d.into_transport().assert_done();
    }

    fn timer() -> Timer {
        Timer {
            on: TimerEvent {
                enabled: true,
                time: TimeOfDay::new(7, 30).unwrap(),
                repeat: TimerRepeat::MonFri,
                days: Weekdays::NONE,
            },
            off: TimerEvent {
                enabled: true,
                time: TimeOfDay::new(19, 0).unwrap(),
                repeat: TimerRepeat::Manual,
                days: Weekdays::of(&[Weekday::Monday, Weekday::Friday]),
            },
            volume: 20,
            input: InputSource::Hdmi1,
            holiday: HolidayApply::Both,
            short_form: false,
        }
    }

    #[test]
    fn timer_15_round_trip() {
        let t = timer();
        let wire = [7, 30, 1, 1, 7, 0, 0, 1, 2, 0, 5, 0b0010_0010, 20, 0x21, 1];
        run(
            MockTransport::new()
                .expect_ack(cmd::TIMERS[3], 0, &[], &wire)
                .expect_ack(cmd::TIMERS[0], 0, &wire, &wire),
            |d| {
                assert_eq!(d.timer(4).unwrap(), t);
                d.set_timer(1, &t).unwrap();
                assert!(matches!(d.timer(8), Err(Error::InvalidArgument(_))));
                assert!(matches!(d.timer(0), Err(Error::InvalidArgument(_))));
            },
        );
    }

    #[test]
    fn timer_13() {
        let wire = [12, 0, 1, 1, 12, 0, 0, 0, 1, 0, 10, 0x14, 0];
        let mut t = timer();
        t.on.time = TimeOfDay::new(0, 0).unwrap();
        t.off.time = TimeOfDay::new(12, 0).unwrap();
        t.off.enabled = false;
        t.on.repeat = TimerRepeat::Everyday;
        t.volume = 10;
        t.input = InputSource::Pc;
        t.holiday = HolidayApply::None;
        run(
            MockTransport::new()
                .expect_ack(cmd::TIMERS[1], 0, &[], &wire)
                .expect_ack(cmd::TIMERS[1], 0, &wire, &wire),
            |d| {
                let got = d.timer(2).unwrap();
                assert!(got.short_form);
                assert_eq!(got.on.time, t.on.time);
                assert_eq!(got.off.time, t.off.time);
                assert_eq!(got.off.repeat, TimerRepeat::Everyday);
                d.set_timer_13(2, &t).unwrap();
            },
        );
    }

    #[test]
    fn clock_minutes() {
        let t = DateTime::new(2012, 3, 4, 13, 5, 0).unwrap();
        let wire = [4, 1, 5, 3, 0x07, 0xDC, 0];
        run(
            MockTransport::new()
                .expect_ack(cmd::CLOCK_M, 0, &[], &wire)
                .expect_ack(cmd::CLOCK_M, 0, &wire, &[]),
            |d| {
                assert_eq!(d.clock_minutes().unwrap(), t);
                d.set_clock_minutes(t).unwrap();
            },
        );
    }

    #[test]
    fn holidays() {
        let h = Holiday {
            start_month: 12,
            start_day: 24,
            end_month: 12,
            end_day: 26,
        };
        run(
            MockTransport::new()
                .expect_ack(cmd::HOLIDAY_SET, 0, &[0, 12, 24, 12, 26], &[0])
                .expect_ack(cmd::HOLIDAY_SET, 0, &[1, 12, 24, 12, 26], &[1])
                .expect_ack(cmd::HOLIDAY_SET, 0, &[2, 0, 0, 0, 0], &[2])
                .expect_ack(cmd::HOLIDAY_GET, 0, &[], &[3, 0, 0, 0, 0])
                .expect_ack(cmd::HOLIDAY_GET, 0, &[1], &[1, 12, 24, 12, 26]),
            |d| {
                d.add_holiday(h).unwrap();
                d.delete_holiday(h).unwrap();
                d.delete_all_holidays().unwrap();
                assert_eq!(d.holiday_count().unwrap(), 3);
                assert_eq!(d.holiday(1).unwrap(), h);
                assert!(
                    d.add_holiday(Holiday {
                        start_month: 13,
                        ..h
                    })
                    .is_err()
                );
            },
        );
    }

    #[test]
    fn dst() {
        let dst = Dst {
            mode: DstMode::Manual,
            start: DstChange {
                month: 3,
                week: WeekOfMonth::Last,
                weekday: Weekday::Sunday,
                time: TimeOfDay::new(2, 0).unwrap(),
            },
            end: DstChange {
                month: 10,
                week: WeekOfMonth::Nth(1),
                weekday: Weekday::Saturday,
                time: TimeOfDay::new(3, 30).unwrap(),
            },
            offset_hours: 1,
            tuner_support: true,
        };
        let set = [2, 2, 4, 0, 2, 0, 9, 0, 6, 3, 30, 0];
        let mut got = set.to_vec();
        got.push(1);
        run(
            MockTransport::new()
                .expect_ack(cmd::DST, 0, &[], &got)
                .expect_ack(cmd::DST, 0, &set, &got),
            |d| {
                assert_eq!(d.dst().unwrap(), dst);
                d.set_dst(&dst).unwrap();
                let mut bad = dst;
                bad.offset_hours = 3;
                assert!(d.set_dst(&bad).is_err());
            },
        );
    }

    #[test]
    fn weekly_restart_bit_order() {
        // python-samsung-mdc: SUN=0, SAT=1, FRI=2, THU=3, WED=4, TUE=5, MON=6.
        let r = WeeklyRestart {
            days: Weekdays::of(&[Weekday::Monday, Weekday::Saturday]),
            time: TimeOfDay::new(4, 15).unwrap(),
        };
        run(
            MockTransport::new()
                .expect_ack(cmd::WEEKLY_RESTART, 0, &[0b0100_0010, 4, 15], &[])
                .expect_ack(cmd::WEEKLY_RESTART, 0, &[], &[0b0000_0001, 23, 0]),
            |d| {
                d.set_weekly_restart(r).unwrap();
                let got = d.weekly_restart().unwrap();
                assert_eq!(got.days.days(), [Weekday::Sunday]);
                assert_eq!(got.time, TimeOfDay::new(23, 0).unwrap());
            },
        );
    }

    #[test]
    fn auto_lamp() {
        let lamp = AutoLamp {
            max_time: TimeOfDay::new(8, 0).unwrap(),
            max_level: 100,
            min_time: TimeOfDay::new(20, 0).unwrap(),
            min_level: 30,
        };
        let wire = [8, 0, 1, 100, 8, 0, 0, 30];
        run(
            MockTransport::new()
                .expect_ack(cmd::AUTO_LAMP, 0, &[], &wire)
                .expect_ack(cmd::AUTO_LAMP, 0, &wire, &wire),
            |d| {
                assert_eq!(d.auto_lamp().unwrap(), lamp);
                d.set_auto_lamp(lamp).unwrap();
            },
        );
    }

    #[test]
    fn weekdays() {
        let w = Weekdays::of(&[Weekday::Sunday, Weekday::Saturday]);
        assert_eq!(w.timer_mask(), 0b0100_0001);
        assert_eq!(Weekdays::from_restart_mask(w.restart_mask()), w);
        assert_eq!(Weekdays::from_timer_mask(0xFF), Weekdays::ALL);
    }
}
