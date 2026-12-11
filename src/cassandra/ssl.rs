use crate::cassandra::error::*;
use crate::cassandra::util::{Protected, ProtectedInner};

use crate::cassandra_sys::cass_ssl_add_trusted_cert_n;
use crate::cassandra_sys::cass_ssl_free;
use crate::cassandra_sys::cass_ssl_new;
use crate::cassandra_sys::cass_ssl_set_cert_n;
use crate::cassandra_sys::cass_ssl_set_min_protocol_version;
use crate::cassandra_sys::cass_ssl_set_private_key_n;
use crate::cassandra_sys::cass_ssl_set_verify_flags;
use crate::cassandra_sys::CassSsl as _Ssl;
use crate::cassandra_sys::CassSslTlsVersion_;

use std::os::raw::c_char;

/// The individual SSL verification levels.
#[derive(Debug, Eq, PartialEq, Copy, Clone, Hash)]
#[allow(non_camel_case_types)] // Names are traditional.
pub enum SslVerifyFlag {
    /// No verification is performed.
    NONE,
    /// The certificate is present and valid.
    PEER_CERT,
    /// The IP address matches the certificate's common name or one of its subject
    /// alternative names. This implies the certificate is also present.
    PEER_IDENTITY,
    /// Do not use. This option relies on a reverse DNS lookup, which does not
    /// protect against man-in-the-middle attacks.
    #[deprecated(note = "relies on reverse DNS, which does not protect against MITM attacks")]
    PEER_IDENTITY_DNS,
}

#[allow(deprecated)] // The deprecated variant still needs its conversions.
mod verify_flag_conversions {
    use super::*;
    use crate::cassandra_sys::CassSslVerifyFlags;

    enhance_nullary_enum!(SslVerifyFlag, CassSslVerifyFlags, {
    (NONE, CASS_SSL_VERIFY_NONE, "NONE"),
    (PEER_CERT, CASS_SSL_VERIFY_PEER_CERT, "PEER_CERT"),
    (PEER_IDENTITY, CASS_SSL_VERIFY_PEER_IDENTITY, "PEER_IDENTITY"),
    (PEER_IDENTITY_DNS, CASS_SSL_VERIFY_PEER_IDENTITY_DNS, "PEER_IDENTITY_DNS"),
    });
}

fn to_bitset(flags: &[SslVerifyFlag]) -> i32 {
    let mut res = 0;
    for f in flags.iter() {
        res |= f.inner().0;
    }
    res as i32
}

/// A TLS protocol version.
#[derive(Debug, Eq, PartialEq, Copy, Clone, Hash)]
#[allow(non_camel_case_types)] // Names are traditional.
#[non_exhaustive]
pub enum SslTlsVersion {
    /// TLS 1.0.
    TLS1,
    /// TLS 1.1.
    TLS1_1,
    /// TLS 1.2.
    TLS1_2,
    /// TLS 1.3. Requires driver 2.17.2 or later, built with OpenSSL 1.1.1 or later.
    TLS1_3,
}

enhance_nullary_enum!(SslTlsVersion, CassSslTlsVersion_, {
    (TLS1, CASS_SSL_VERSION_TLS1, "TLS1"),
    (TLS1_1, CASS_SSL_VERSION_TLS1_1, "TLS1_1"),
    (TLS1_2, CASS_SSL_VERSION_TLS1_2, "TLS1_2"),
    (TLS1_3, CASS_SSL_VERSION_TLS1_3, "TLS1_3"),
});

/// Describes the SSL configuration of a cluster.
#[derive(Debug)]
pub struct Ssl(*mut _Ssl);

// The underlying C type has no thread-local state, and forbids only concurrent
// mutation/free: https://datastax.github.io/cpp-driver/topics/#thread-safety
unsafe impl Send for Ssl {}
unsafe impl Sync for Ssl {}

impl ProtectedInner<*mut _Ssl> for Ssl {
    fn inner(&self) -> *mut _Ssl {
        self.0
    }
}

impl Protected<*mut _Ssl> for Ssl {
    fn build(inner: *mut _Ssl) -> Self {
        if inner.is_null() {
            panic!("Unexpected null pointer")
        };
        Ssl(inner)
    }
}

impl Drop for Ssl {
    /// Frees a SSL context instance.
    fn drop(&mut self) {
        unsafe { cass_ssl_free(self.0) }
    }
}

impl Default for Ssl {
    /// Creates a new SSL context.
    fn default() -> Ssl {
        unsafe { Ssl(cass_ssl_new()) }
    }
}

impl Ssl {
    /// Adds a trusted certificate, in PEM format. This is used to verify
    /// the peer's certificate.
    pub fn add_trusted_cert(&mut self, cert: impl AsRef<str>) -> Result<&mut Self> {
        let cert = cert.as_ref();
        unsafe {
            let cert_ptr = cert.as_ptr() as *const c_char;
            cass_ssl_add_trusted_cert_n(self.0, cert_ptr, cert.len()).to_result(self)
        }
    }

    /// Sets verification performed on the peer's certificate. See
    /// [`SslVerifyFlag`] for the meaning of each flag.
    ///
    /// <b>Default:</b> `SslVerifyFlag::PEER_CERT`
    pub fn set_verify_flags(&mut self, flags: &[SslVerifyFlag]) {
        unsafe { cass_ssl_set_verify_flags(self.0, to_bitset(flags)) }
    }

    /// Set client-side certificate chain, in PEM format. This is used to
    /// authenticate the client on the server-side. This should contain the entire
    /// certificate chain starting with the certificate itself.
    pub fn set_cert(&mut self, cert: &str) -> Result<&mut Self> {
        unsafe {
            let cert_ptr = cert.as_ptr() as *const c_char;
            cass_ssl_set_cert_n(self.0, cert_ptr, cert.len()).to_result(self)
        }
    }

    /// Set client-side private key, in PEM format. This is used to authenticate
    /// the client on the server-side. `password` is used to decrypt the key; pass
    /// an empty string if the key is not encrypted.
    pub fn set_private_key(&mut self, key: &str, password: &str) -> Result<&mut Self> {
        unsafe {
            let key_ptr = key.as_ptr() as *const c_char;
            let password_ptr = password.as_ptr() as *const c_char;
            cass_ssl_set_private_key_n(self.0, key_ptr, key.len(), password_ptr, password.len())
                .to_result(self)
        }
    }

    /// Set minimum TLS version. This helps avoid TLS downgrade attacks.
    ///
    /// Requires driver 2.17.0 or later.
    ///
    /// Returns `LIB_BAD_PARAMS` if the driver does not support the version, for
    /// example `TLS1_3` with a driver earlier than 2.17.2.
    pub fn set_min_protocol_version(
        &mut self,
        min_tls_version: SslTlsVersion,
    ) -> Result<&mut Self> {
        unsafe {
            cass_ssl_set_min_protocol_version(self.0, min_tls_version.inner()).to_result(self)
        }
    }
}
