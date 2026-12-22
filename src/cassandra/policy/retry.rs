use crate::cassandra::error::*;
use crate::cassandra::util::{Protected, ProtectedInner};
use crate::cassandra_sys::cass_retry_policy_default_new;
use crate::cassandra_sys::cass_retry_policy_downgrading_consistency_new;
use crate::cassandra_sys::cass_retry_policy_fallthrough_new;
use crate::cassandra_sys::cass_retry_policy_free;
use crate::cassandra_sys::cass_retry_policy_logging_new;
use crate::cassandra_sys::CassRetryPolicy as _RetryPolicy;
use crate::cassandra_sys::CASS_ERROR_LIB_BAD_PARAMS;

/// The selected retry policy
#[derive(Debug)]
pub struct RetryPolicy(*mut _RetryPolicy);

// The underlying C type has no thread-local state, and forbids only concurrent
// mutation/free: https://datastax.github.io/cpp-driver/topics/#thread-safety
unsafe impl Send for RetryPolicy {}
unsafe impl Sync for RetryPolicy {}

impl ProtectedInner<*mut _RetryPolicy> for RetryPolicy {
    fn inner(&self) -> *mut _RetryPolicy {
        self.0
    }
}

impl Protected<*mut _RetryPolicy> for RetryPolicy {
    fn build(inner: *mut _RetryPolicy) -> Self {
        if inner.is_null() {
            panic!("Unexpected null pointer")
        };
        RetryPolicy(inner)
    }
}

impl RetryPolicy {
    /// The default retry policy
    pub fn default_new() -> Self {
        unsafe { RetryPolicy::build(cass_retry_policy_default_new()) }
    }

    /// A retry policy that retries requests with a lower consistency level.
    ///
    /// <b>Important:</b> This policy can break consistency guarantees. As well as
    /// the cases the default policy retries, it retries with a lower consistency
    /// level when some, but not enough, replicas respond. For a write timeout, it
    /// can report success if any replica responded.
    ///
    /// Deprecated in the driver: it should not be used in new applications, because
    /// it can lead to unexpected behavior when the cluster is degraded. Instead, use
    /// the lowest consistency level that each statement can tolerate.
    #[deprecated(note = "can break consistency guarantees; use per-statement consistency")]
    pub fn downgrading_consistency_new() -> Self {
        unsafe { RetryPolicy(cass_retry_policy_downgrading_consistency_new()) }
    }

    /// A retry policy that never retries or ignores a failed request. The
    /// error is returned to the application.
    pub fn fallthrough_new() -> Self {
        unsafe { RetryPolicy(cass_retry_policy_fallthrough_new()) }
    }

    /// A retry policy that logs the decisions of `child_retry_policy`, at INFO
    /// level.
    ///
    /// Returns an error if `child_retry_policy` is itself a logging policy.
    pub fn logging_new(child_retry_policy: RetryPolicy) -> Result<Self> {
        unsafe {
            let policy = cass_retry_policy_logging_new(child_retry_policy.0);
            if policy.is_null() {
                Err(CASS_ERROR_LIB_BAD_PARAMS.to_error())
            } else {
                Ok(RetryPolicy::build(policy))
            }
        }
    }
}

impl Drop for RetryPolicy {
    fn drop(&mut self) {
        unsafe {
            cass_retry_policy_free(self.0);
        }
    }
}
