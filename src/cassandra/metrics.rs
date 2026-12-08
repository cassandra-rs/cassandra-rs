use crate::cassandra_sys::CassMetrics as _CassMetrics;

/// Metrics about the current session.
///
/// The latency fields come from a histogram of request latencies. By default the
/// histogram covers the whole life of the session; see
/// [`Cluster::set_histogram_refresh_interval`](crate::Cluster::set_histogram_refresh_interval).
#[derive(Debug)]
pub struct SessionMetrics {
    /// Minimum request latency, in microseconds.
    pub min_us: u64,
    /// Maximum request latency, in microseconds.
    pub max_us: u64,
    /// Mean request latency, in microseconds.
    pub mean_us: u64,
    /// Standard deviation of the request latency, in microseconds.
    pub stddev_us: u64,
    /// Median request latency, in microseconds.
    pub median_us: u64,
    /// 75th percentile request latency, in microseconds.
    pub percentile_75th_us: u64,
    /// 95th percentile request latency, in microseconds.
    pub percentile_95th_us: u64,
    /// 98th percentile request latency, in microseconds.
    pub percentile_98th_us: u64,
    /// 99th percentile request latency, in microseconds.
    pub percentile_99th_us: u64,
    /// 99.9th percentile request latency, in microseconds.
    pub percentile_999th_us: u64,

    /// Mean request rate, in requests per second.
    pub mean_rate_per_sec: f64,
    /// One-minute rate, in requests per second. (The field name has a typo.)
    pub one_minute_rate_per_seq: f64,
    /// Five-minute rate, in requests per second.
    pub five_minute_rate_per_sec: f64,
    /// Fifteen-minute rate, in requests per second.
    pub fifteen_minute_rate_per_sec: f64,

    /// The total number of connections.
    pub total_connections: u64,
    /// Deprecated in the driver; always the same as `total_connections`.
    pub available_connections: u64,
    /// Deprecated in the driver; always 0.
    pub exceeded_pending_requests_water_mark: u64,
    /// Deprecated in the driver; always 0.
    pub exceeded_write_bytes_water_mark: u64,

    /// Number of connection timeouts.
    pub connection_timeouts: u64,
    /// Deprecated in the driver; always 0.
    pub pending_request_timeouts: u64,
    /// Number of request timeouts.
    pub request_timeouts: u64,
}

impl SessionMetrics {
    /// Build session metrics from underlying type.
    pub(crate) fn build(inner: *const _CassMetrics) -> Self {
        let inner = unsafe { &*inner };
        SessionMetrics {
            min_us: inner.requests.min,
            max_us: inner.requests.max,
            mean_us: inner.requests.mean,
            stddev_us: inner.requests.stddev,
            median_us: inner.requests.median,
            percentile_75th_us: inner.requests.percentile_75th,
            percentile_95th_us: inner.requests.percentile_95th,
            percentile_98th_us: inner.requests.percentile_98th,
            percentile_99th_us: inner.requests.percentile_99th,
            percentile_999th_us: inner.requests.percentile_999th,
            mean_rate_per_sec: inner.requests.mean_rate,
            one_minute_rate_per_seq: inner.requests.one_minute_rate,
            five_minute_rate_per_sec: inner.requests.five_minute_rate,
            fifteen_minute_rate_per_sec: inner.requests.fifteen_minute_rate,
            total_connections: inner.stats.total_connections,
            available_connections: inner.stats.available_connections,
            exceeded_pending_requests_water_mark: inner.stats.exceeded_pending_requests_water_mark,
            exceeded_write_bytes_water_mark: inner.stats.exceeded_write_bytes_water_mark,
            connection_timeouts: inner.errors.connection_timeouts,
            pending_request_timeouts: inner.errors.pending_request_timeouts,
            request_timeouts: inner.errors.request_timeouts,
        }
    }
}
