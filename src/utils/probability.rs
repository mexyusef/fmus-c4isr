//! Probability and statistical utilities

use serde::{Deserialize, Serialize};
use std::fmt;

/// Probability value (0.0 to 1.0)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Probability(f64);

impl Probability {
    /// Create a new probability (clamped to 0.0-1.0)
    pub fn new(value: f64) -> Self {
        Self(value.clamp(0.0, 1.0))
    }

    /// Create from percentage (0-100)
    pub fn from_percentage(percentage: f64) -> Self {
        Self::new(percentage / 100.0)
    }

    /// Get raw value
    pub fn value(&self) -> f64 {
        self.0
    }

    /// Get as percentage
    pub fn as_percentage(&self) -> f64 {
        self.0 * 100.0
    }

    /// Complement (1 - p)
    pub fn complement(&self) -> Self {
        Self(1.0 - self.0)
    }

    /// Combine with another probability using AND logic
    pub fn and(&self, other: &Self) -> Self {
        Self(self.0 * other.0)
    }

    /// Combine with another probability using OR logic
    pub fn or(&self, other: &Self) -> Self {
        Self(self.0 + other.0 - (self.0 * other.0))
    }

    /// Combine with another probability using XOR logic
    pub fn xor(&self, other: &Self) -> Self {
        Self(self.0 + other.0 - 2.0 * (self.0 * other.0))
    }
}

impl Default for Probability {
    fn default() -> Self {
        Self(0.5)
    }
}

impl fmt::Display for Probability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1}%", self.as_percentage())
    }
}

/// Reliability measurement
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Reliability {
    /// Mean time between failures in hours
    pub mtbf_hours: f64,
    /// Mean time to repair in hours
    pub mttr_hours: f64,
}

impl Reliability {
    /// Create a new reliability measurement
    pub fn new(mtbf_hours: f64, mttr_hours: f64) -> Self {
        Self { mtbf_hours, mttr_hours }
    }

    /// Calculate availability
    pub fn availability(&self) -> Probability {
        let availability = self.mtbf_hours / (self.mtbf_hours + self.mttr_hours);
        Probability::new(availability)
    }

    /// Calculate failure rate per hour
    pub fn failure_rate_per_hour(&self) -> f64 {
        1.0 / self.mtbf_hours
    }

    /// Calculate probability of failure over time period
    pub fn failure_probability(&self, hours: f64) -> Probability {
        let lambda = self.failure_rate_per_hour();
        let prob = 1.0 - (-lambda * hours).exp();
        Probability::new(prob)
    }

    /// Calculate probability of survival over time period
    pub fn survival_probability(&self, hours: f64) -> Probability {
        self.failure_probability(hours).complement()
    }
}

impl Default for Reliability {
    fn default() -> Self {
        Self {
            mtbf_hours: 1000.0,
            mttr_hours: 2.0,
        }
    }
}

impl fmt::Display for Reliability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MTBF: {:.1}h, MTTR: {:.1}h, Availability: {}", 
               self.mtbf_hours, self.mttr_hours, self.availability())
    }
}

/// Confidence level for estimates and measurements
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum ConfidenceLevel {
    Low,
    Medium,
    High,
    VeryHigh,
}

impl ConfidenceLevel {
    /// Get numeric confidence value
    pub fn value(&self) -> f64 {
        match self {
            ConfidenceLevel::Low => 0.25,
            ConfidenceLevel::Medium => 0.50,
            ConfidenceLevel::High => 0.75,
            ConfidenceLevel::VeryHigh => 0.90,
        }
    }

    /// Get as probability
    pub fn as_probability(&self) -> Probability {
        Probability::new(self.value())
    }
}

impl Default for ConfidenceLevel {
    fn default() -> Self {
        ConfidenceLevel::Medium
    }
}

impl fmt::Display for ConfidenceLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfidenceLevel::Low => write!(f, "Low"),
            ConfidenceLevel::Medium => write!(f, "Medium"),
            ConfidenceLevel::High => write!(f, "High"),
            ConfidenceLevel::VeryHigh => write!(f, "Very High"),
        }
    }
}

/// Statistical distribution for modeling uncertainty
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Distribution {
    /// Uniform distribution between min and max
    Uniform { min: f64, max: f64 },
    /// Normal distribution with mean and standard deviation
    Normal { mean: f64, std_dev: f64 },
    /// Exponential distribution with rate parameter
    Exponential { rate: f64 },
    /// Beta distribution with alpha and beta parameters
    Beta { alpha: f64, beta: f64 },
}

impl Distribution {
    /// Sample a value from the distribution
    pub fn sample(&self) -> f64 {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        match self {
            Distribution::Uniform { min, max } => rng.gen_range(*min..*max),
            Distribution::Normal { mean, std_dev } => {
                // Box-Muller transform for normal distribution
                let u1: f64 = rng.gen();
                let u2: f64 = rng.gen();
                let z0 = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
                mean + std_dev * z0
            },
            Distribution::Exponential { rate } => {
                let u: f64 = rng.gen();
                -u.ln() / rate
            },
            Distribution::Beta { alpha, beta } => {
                // Simple rejection sampling for beta distribution
                loop {
                    let u1: f64 = rng.gen();
                    let u2: f64 = rng.gen();
                    let x = u1.powf(1.0 / alpha);
                    let y = u2.powf(1.0 / beta);
                    let sum = x + y;
                    if sum <= 1.0 {
                        return x / sum;
                    }
                }
            }
        }
    }

    /// Get mean value
    pub fn mean(&self) -> f64 {
        match self {
            Distribution::Uniform { min, max } => (min + max) / 2.0,
            Distribution::Normal { mean, .. } => *mean,
            Distribution::Exponential { rate } => 1.0 / rate,
            Distribution::Beta { alpha, beta } => alpha / (alpha + beta),
        }
    }

    /// Get variance
    pub fn variance(&self) -> f64 {
        match self {
            Distribution::Uniform { min, max } => (max - min).powi(2) / 12.0,
            Distribution::Normal { std_dev, .. } => std_dev.powi(2),
            Distribution::Exponential { rate } => 1.0 / rate.powi(2),
            Distribution::Beta { alpha, beta } => {
                (alpha * beta) / ((alpha + beta).powi(2) * (alpha + beta + 1.0))
            }
        }
    }

    /// Get standard deviation
    pub fn std_dev(&self) -> f64 {
        self.variance().sqrt()
    }
}

/// Monte Carlo simulation helper
pub struct MonteCarloSimulation {
    iterations: usize,
}

impl MonteCarloSimulation {
    /// Create a new Monte Carlo simulation
    pub fn new(iterations: usize) -> Self {
        Self { iterations }
    }

    /// Run simulation with a function that returns a result
    pub fn run<F>(&self, mut simulation_fn: F) -> Vec<f64>
    where
        F: FnMut() -> f64,
    {
        (0..self.iterations)
            .map(|_| simulation_fn())
            .collect()
    }

    /// Calculate statistics from results
    pub fn statistics(&self, results: &[f64]) -> Statistics {
        let n = results.len() as f64;
        let mean = results.iter().sum::<f64>() / n;
        let variance = results.iter()
            .map(|x| (x - mean).powi(2))
            .sum::<f64>() / n;
        let std_dev = variance.sqrt();
        
        let mut sorted = results.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        let min = sorted[0];
        let max = sorted[sorted.len() - 1];
        let median = if sorted.len() % 2 == 0 {
            (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]) / 2.0
        } else {
            sorted[sorted.len() / 2]
        };

        Statistics {
            mean,
            median,
            std_dev,
            variance,
            min,
            max,
            count: results.len(),
        }
    }
}

/// Statistical summary
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Statistics {
    pub mean: f64,
    pub median: f64,
    pub std_dev: f64,
    pub variance: f64,
    pub min: f64,
    pub max: f64,
    pub count: usize,
}

impl fmt::Display for Statistics {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Mean: {:.3}, Median: {:.3}, StdDev: {:.3}, Range: [{:.3}, {:.3}], N: {}",
               self.mean, self.median, self.std_dev, self.min, self.max, self.count)
    }
}
