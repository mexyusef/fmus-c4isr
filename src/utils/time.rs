//! Time and duration utilities

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Time duration with military-friendly units
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TimeDuration {
    milliseconds: i64,
}

impl TimeDuration {
    /// Create from milliseconds
    pub fn milliseconds(ms: i64) -> Self {
        Self { milliseconds: ms }
    }

    /// Create from seconds
    pub fn seconds(s: i64) -> Self {
        Self { milliseconds: s * 1000 }
    }

    /// Create from minutes
    pub fn minutes(m: i64) -> Self {
        Self { milliseconds: m * 60 * 1000 }
    }

    /// Create from hours
    pub fn hours(h: i64) -> Self {
        Self { milliseconds: h * 60 * 60 * 1000 }
    }

    /// Create from days
    pub fn days(d: i64) -> Self {
        Self { milliseconds: d * 24 * 60 * 60 * 1000 }
    }

    /// Get value in milliseconds
    pub fn as_milliseconds(&self) -> i64 {
        self.milliseconds
    }

    /// Get value in seconds
    pub fn as_seconds(&self) -> i64 {
        self.milliseconds / 1000
    }

    /// Get value in minutes
    pub fn as_minutes(&self) -> i64 {
        self.milliseconds / (60 * 1000)
    }

    /// Get value in hours
    pub fn as_hours(&self) -> i64 {
        self.milliseconds / (60 * 60 * 1000)
    }

    /// Get value in days
    pub fn as_days(&self) -> i64 {
        self.milliseconds / (24 * 60 * 60 * 1000)
    }

    /// Convert to chrono Duration
    pub fn to_chrono_duration(&self) -> Duration {
        Duration::milliseconds(self.milliseconds)
    }

    /// Create from chrono Duration
    pub fn from_chrono_duration(duration: Duration) -> Self {
        Self {
            milliseconds: duration.num_milliseconds(),
        }
    }
}

impl Default for TimeDuration {
    fn default() -> Self {
        Self::minutes(5)
    }
}

impl fmt::Display for TimeDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total_seconds = self.as_seconds();
        let days = total_seconds / (24 * 60 * 60);
        let hours = (total_seconds % (24 * 60 * 60)) / (60 * 60);
        let minutes = (total_seconds % (60 * 60)) / 60;
        let seconds = total_seconds % 60;

        if days > 0 {
            write!(f, "{}d {}h {}m", days, hours, minutes)
        } else if hours > 0 {
            write!(f, "{}h {}m", hours, minutes)
        } else if minutes > 0 {
            write!(f, "{}m {}s", minutes, seconds)
        } else {
            write!(f, "{}s", seconds)
        }
    }
}

/// Military time format utilities
pub struct MilitaryTime;

impl MilitaryTime {
    /// Format DateTime as military time (DDHHMMZ MMM YY)
    pub fn format_dtg(dt: &DateTime<Utc>) -> String {
        dt.format("%d%H%MZ %b %y").to_string().to_uppercase()
    }

    /// Format DateTime as Zulu time (HHMMZ)
    pub fn format_zulu(dt: &DateTime<Utc>) -> String {
        dt.format("%H%MZ").to_string()
    }

    /// Format DateTime as local time with timezone
    pub fn format_local(dt: &DateTime<Utc>, tz_offset: i32) -> String {
        let local_dt = *dt + Duration::hours(tz_offset as i64);
        format!("{}L", local_dt.format("%H%M"))
    }

    /// Parse military DTG format
    pub fn parse_dtg(dtg: &str) -> Result<DateTime<Utc>, chrono::ParseError> {
        DateTime::parse_from_str(dtg, "%d%H%MZ %b %y")
            .map(|dt| dt.with_timezone(&Utc))
    }
}

/// Time window for operations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeWindow {
    /// Start time
    pub start: DateTime<Utc>,
    /// End time
    pub end: DateTime<Utc>,
    /// Window type
    pub window_type: TimeWindowType,
}

impl TimeWindow {
    /// Create a new time window
    pub fn new(start: DateTime<Utc>, end: DateTime<Utc>, window_type: TimeWindowType) -> Self {
        Self {
            start,
            end,
            window_type,
        }
    }

    /// Create a window from start time and duration
    pub fn from_duration(start: DateTime<Utc>, duration: TimeDuration, window_type: TimeWindowType) -> Self {
        let end = start + duration.to_chrono_duration();
        Self {
            start,
            end,
            window_type,
        }
    }

    /// Get duration of the window
    pub fn duration(&self) -> TimeDuration {
        TimeDuration::from_chrono_duration(self.end - self.start)
    }

    /// Check if a time is within this window
    pub fn contains(&self, time: &DateTime<Utc>) -> bool {
        *time >= self.start && *time <= self.end
    }

    /// Check if this window overlaps with another
    pub fn overlaps(&self, other: &TimeWindow) -> bool {
        self.start <= other.end && self.end >= other.start
    }

    /// Get overlap duration with another window
    pub fn overlap_duration(&self, other: &TimeWindow) -> Option<TimeDuration> {
        if !self.overlaps(other) {
            return None;
        }

        let overlap_start = self.start.max(other.start);
        let overlap_end = self.end.min(other.end);
        Some(TimeDuration::from_chrono_duration(overlap_end - overlap_start))
    }
}

/// Types of time windows
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TimeWindowType {
    /// Execution window
    Execution,
    /// Planning window
    Planning,
    /// Preparation window
    Preparation,
    /// Coordination window
    Coordination,
    /// Communication window
    Communication,
    /// Intelligence collection window
    IntelligenceCollection,
    /// Surveillance window
    Surveillance,
    /// Reconnaissance window
    Reconnaissance,
}

impl fmt::Display for TimeWindowType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TimeWindowType::Execution => write!(f, "Execution"),
            TimeWindowType::Planning => write!(f, "Planning"),
            TimeWindowType::Preparation => write!(f, "Preparation"),
            TimeWindowType::Coordination => write!(f, "Coordination"),
            TimeWindowType::Communication => write!(f, "Communication"),
            TimeWindowType::IntelligenceCollection => write!(f, "Intelligence Collection"),
            TimeWindowType::Surveillance => write!(f, "Surveillance"),
            TimeWindowType::Reconnaissance => write!(f, "Reconnaissance"),
        }
    }
}

/// Battle rhythm for command operations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BattleRhythm {
    /// Cycle duration
    pub cycle_duration: TimeDuration,
    /// Key events in the cycle
    pub events: Vec<BattleRhythmEvent>,
    /// Start time of the rhythm
    pub start_time: DateTime<Utc>,
}

impl BattleRhythm {
    /// Create a new battle rhythm
    pub fn new(cycle_duration: TimeDuration, start_time: DateTime<Utc>) -> Self {
        Self {
            cycle_duration,
            events: Vec::new(),
            start_time,
        }
    }

    /// Add an event to the battle rhythm
    pub fn add_event(&mut self, event: BattleRhythmEvent) {
        self.events.push(event);
        self.events.sort_by_key(|e| e.offset);
    }

    /// Get the next occurrence of an event type
    pub fn next_event(&self, event_type: &BattleRhythmEventType, from_time: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let event = self.events.iter().find(|e| e.event_type == *event_type)?;
        
        let cycles_elapsed = (from_time - self.start_time).num_milliseconds() / self.cycle_duration.as_milliseconds();
        let next_cycle = cycles_elapsed + 1;
        
        let next_event_time = self.start_time 
            + Duration::milliseconds(next_cycle * self.cycle_duration.as_milliseconds())
            + event.offset.to_chrono_duration();
            
        Some(next_event_time)
    }

    /// Get all events in a time window
    pub fn events_in_window(&self, window: &TimeWindow) -> Vec<(DateTime<Utc>, &BattleRhythmEvent)> {
        let mut result = Vec::new();
        
        let start_cycle = (window.start - self.start_time).num_milliseconds() / self.cycle_duration.as_milliseconds();
        let end_cycle = (window.end - self.start_time).num_milliseconds() / self.cycle_duration.as_milliseconds() + 1;
        
        for cycle in start_cycle..=end_cycle {
            let cycle_start = self.start_time + Duration::milliseconds(cycle * self.cycle_duration.as_milliseconds());
            
            for event in &self.events {
                let event_time = cycle_start + event.offset.to_chrono_duration();
                if window.contains(&event_time) {
                    result.push((event_time, event));
                }
            }
        }
        
        result.sort_by_key(|(time, _)| *time);
        result
    }
}

/// Event in a battle rhythm
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BattleRhythmEvent {
    /// Type of event
    pub event_type: BattleRhythmEventType,
    /// Offset from cycle start
    pub offset: TimeDuration,
    /// Duration of the event
    pub duration: TimeDuration,
    /// Description
    pub description: String,
}

impl BattleRhythmEvent {
    /// Create a new battle rhythm event
    pub fn new(
        event_type: BattleRhythmEventType,
        offset: TimeDuration,
        duration: TimeDuration,
        description: String,
    ) -> Self {
        Self {
            event_type,
            offset,
            duration,
            description,
        }
    }
}

/// Types of battle rhythm events
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BattleRhythmEventType {
    /// Command briefing
    CommandBriefing,
    /// Intelligence update
    IntelligenceUpdate,
    /// Operations update
    OperationsUpdate,
    /// Logistics update
    LogisticsUpdate,
    /// Planning session
    PlanningSession,
    /// Decision point
    DecisionPoint,
    /// Coordination call
    CoordinationCall,
    /// Battle damage assessment
    BattleDamageAssessment,
}

impl fmt::Display for BattleRhythmEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BattleRhythmEventType::CommandBriefing => write!(f, "Command Briefing"),
            BattleRhythmEventType::IntelligenceUpdate => write!(f, "Intelligence Update"),
            BattleRhythmEventType::OperationsUpdate => write!(f, "Operations Update"),
            BattleRhythmEventType::LogisticsUpdate => write!(f, "Logistics Update"),
            BattleRhythmEventType::PlanningSession => write!(f, "Planning Session"),
            BattleRhythmEventType::DecisionPoint => write!(f, "Decision Point"),
            BattleRhythmEventType::CoordinationCall => write!(f, "Coordination Call"),
            BattleRhythmEventType::BattleDamageAssessment => write!(f, "Battle Damage Assessment"),
        }
    }
}
