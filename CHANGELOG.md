# Changelog

All notable changes to this project will be documented in this file.

This file's format is based on [Keep a Changelog](http://keepachangelog.com/)
and this project adheres to [Semantic Versioning](http://semver.org/). The
version number is tracked in `Cargo.toml`.

## [Unreleased]

### Added

### Changed

### Fixed

## [4.1.0] - 2026-12-11

### Added
- `SslTlsVersion::TLS1_3`. `Ssl::set_min_protocol_version` accepts it with driver
  2.17.2 or later, built with OpenSSL 1.1.1 or later; other drivers return
  `LIB_BAD_PARAMS`.

### Changed
- Require `cassandra-cpp-sys` 2.1, whose bindings match driver 2.17.2. The driver
  requirements are otherwise unchanged; only `TLS1_3` needs driver 2.17.2.
- `Cluster::set_load_balance_dc_aware` documents that, from driver 2.17.2, an empty
  `local_dc` uses the data center of the first connected node. Earlier drivers
  reject it.
- CI tests against driver 2.17.2.

## [4.0.0] - 2026-12-08

This is a breaking release. It requires `cassandra-cpp-sys` 2.0. See
[the README](README.md#driver-enums-and-safer-lookups-version-40) for a summary.

### Added
- `CassErrorCode::UNRECOGNIZED(u32)`, for error codes that the crate does not know.
  It holds the raw driver error code.
- `ColumnType`, returned by `ColumnMeta::get_type`.

### Changed
- Use `cassandra-cpp-sys` 2.0. Its C enums are newtype structs, so the driver can no
  longer hand Rust an enum value that does not exist.
- `Consistency`, `WriteType` and `ValueType` are `#[non_exhaustive]`, and values
  that the crate does not know map to their `UNKNOWN` variant.
- `SslTlsVersion` is a Rust enum (`TLS1`, `TLS1_1`, `TLS1_2`) instead of a
  re-export of the `cassandra-cpp-sys` enum.
- These methods return `Option` instead of panicking: `SchemaMeta::get_keyspace_by_name`,
  `TableMeta::column_by_name` and `column`, `FunctionMeta::argument_type_by_name`
  and `field_by_name`, `AggregateMeta::argument_type`, `CassResult::column_data_type`,
  `PreparedStatement::parameter_data_type` and `parameter_data_type_by_name`,
  `DataType::sub_data_type` and `sub_data_type_by_name`.
- `RetryPolicy::logging_new` returns `Result`.
- `Cluster::set_exponential_reconnect` and `Statement::set_statement_request_timeout`
  return `Result`, instead of ignoring the driver's error.
- `DataType::type_name`, `keyspace`, `class_name` and `sub_type_name` return
  `Result<String>`. `DataType::get_type`, `set_type_name`, `set_keyspace` and
  `set_class_name` are methods instead of associated functions that consumed the
  `DataType`.
- The `DataType` and `CustomPayload` mutators take `&mut self`.
- Remove unused generic parameters from `Cluster::set_load_balance_dc_aware`,
  `DataType::sub_type_count`, `DataType::add_sub_value_type` and the `DataType`
  by-name methods.
- Rename `SessionMetrics::one_minute_rate_per_seq` to `one_minute_rate_per_sec`.

### Removed
- The `early_access_min_tls_version` feature.
- The `Cluster` setters that have had no effect since driver 2.10:
  `set_queue_size_event`, `set_max_connections_per_host`,
  `set_max_concurrent_creation`, `set_max_concurrent_requests_threshold`,
  `set_max_requests_per_flush`, `set_write_bytes_high_water_mark`,
  `set_write_bytes_low_water_mark`, `set_pending_requests_high_water_mark` and
  `set_pending_requests_low_water_mark`.
- `Cluster::set_reconnect_wait_time`. Use `set_constant_reconnect`.
- `KeyspaceMeta::user_type_iter`. Use `user_type_meta_iter`.

### Fixed
- Undefined behaviour when the driver returned an enum value that the crate did not
  list, for example a server error code, a consistency level or a write type from an
  error response.
- `CassErrorCode` for an unknown code had an empty description. It is now
  "Unrecognized error code 0x...".
- Data races: the `DataType` and `CustomPayload` mutators took `&self` on `Sync`
  types.

## [3.1.0] - 2026-12-08

### Added
- `Cluster::set_histogram_refresh_interval`, which sets how often the latency
  histograms in `Session::get_metrics` are refreshed. Without it, they cover the
  whole life of the session.
- `Cluster::set_constant_reconnect`, the replacement for the deprecated
  `Cluster::set_reconnect_wait_time`.
- `KeyspaceMeta::user_type_meta_iter` and `UserTypeMetaIterator`, which iterate over
  the data types of the UDTs in a keyspace.

### Changed
- Require `cassandra-cpp-sys` 1.2. CI tests against driver 2.17.1, from its new
  home at `apache/cassandra-cpp-driver`. Driver 2.16 is still supported, but
  `Ssl::set_min_protocol_version` and the new `Cluster::set_histogram_refresh_interval`
  need driver 2.17.0 or later: a program that calls them fails to link against an
  older driver.
- `Ssl::set_min_protocol_version` and `SslTlsVersion` are always available. The
  `early_access_min_tls_version` feature is deprecated and does nothing; it will be
  removed in the next breaking release.
- Correct the documentation of many methods, checked against the driver 2.17.1 header
  and source. In particular, `Cluster::set_use_schema` does not disable token-aware
  routing (the driver changed this in 2.4.3), and the default timestamp generator is
  the client-side monotonic generator, not the server-side one.
- Deprecate the methods that wrap deprecated driver functions: nine `Cluster` setters
  that have had no effect since driver 2.10, `Cluster::set_reconnect_wait_time`,
  `RetryPolicy::downgrading_consistency_new`, `SslVerifyFlag::PEER_IDENTITY_DNS`
  (relies on reverse DNS, which does not protect against man-in-the-middle attacks),
  and `KeyspaceMeta::user_type_iter` (see Fixed).
- CI: replace the retired Ubuntu 20.04 runners with 24.04, and update the actions.

### Fixed
- Undefined behaviour reachable from safe code:
  - `Cluster::set_whitelist_filtering`, `TableMeta::column_by_name` and
    `TableMeta::field_by_name` passed strings without a NUL terminator to driver
    functions that read up to a NUL.
  - Slices built from driver output (for example, a null custom payload value or a
    missing metadata string) used `slice::from_raw_parts` on a null pointer.
- `Ssl::set_private_key` passed the key instead of the password, so encrypted keys
  could not be used.
- `DataType`, `List`, `Set`, `Map` and `Tuple` constructors that the driver cannot
  satisfy now panic with a clear message, instead of keeping a NULL pointer.
- `Value::get_set` failed for every tuple.
- `KeyspaceMeta::user_type_iter` panicked if the keyspace had any UDTs. Use
  `user_type_meta_iter` instead.
- The schema metadata iterators (`FunctionIterator`, `TableIterator`,
  `KeyspaceIterator`, `ColumnIterator` and `FieldIterator`) leaked the driver iterator.
- `DataType::sub_type_count` called a deprecated driver function.
- The decimal round-trip test failed with bigdecimal 0.4.11, and half of it tested
  nothing.

## [3.0.2] - 2024-06-18

### Changed
- Update repo location from
  [Metaswitch/cassandra-rs](https://github.com/Metaswitch/cassandra-rs) to
  [cassandra-rs/cassandra-rs](https://github.com/cassandra-rs/cassandra-rs),
  and update maintainer's affiliation.

## [3.0.1] - 2024-02-29

### Fixed
- Expose `Row::iter` (which was inadvertently made private in 3.0.0).

## [3.0.0] - 2024-02-28

### Added
- `get_decimal()` now gets a Cassanda decimal value as `BigDecimal`,
  `bind_decimal()` does the reverse.

### Changed
- Date type is now `u32`.

### Fixed
- Soundness issue fixed - the various iterators no longer implement
  `std::iter::Iterator`, but instead a new `LendingIterator` trait.
  For migration guide, see [`README`](README.md#lending-iterator-api-version-30).
- Many types now take a lifetime argument, e.g., `Value` is now `Value<'a>`,
  `ResultIterator` is now `ResultIterator<'a>`.
- `RowIterator` no longer implements `Display` (since it would consume the
  iterator); however `Row` does.
- `Result::into_iter()` and `Row::into_iter()` are now both `iter()`, since they
  do not consume their argument.
- `TupleIterator` is removed - it was never used, since you use the set iterator
  (Value::get_set()) for lists, sets, and tuples.
- `ConstDataType::sub_data_by_name` and `ConstDataType::sub_type_name` now take
  `&self` rather than an explicit argument.
- `FunctionMeta::argument` now returns the name and type, rather than just `()`.
- The underlying raw pointer is no longer exposed as a field of `Cluster`,
  `ResultIterator`, and `RowIterator`.
- Many types now implement `Sync` as well as `Send`.

## [2.0.1] - 2023-06-08

### Fixed
- Fix bug where `connect_keyspace` was not `Send`
- Fixed some rustc and clippy warnings.

## [2.0.0] - 2023-03-13
### Changed
- All functions were converted to be asynchronous. This allows for better performance, as asynchronous functions can run in parallel and make better use of system resources.
- The macro `stmt!` was changed from a macro to a function, named `statement`. This change fundamentally alters how the API is used and was made to provide a more intuitive and clear interface for users.
- The wait function was replaced with await from the tokio runtime. This change was made to take advantage of the asynchronous capabilities of the tokio runtime, allowing for better performance and scalability in Cassandra operations.

### Fixed
- The main development branch is now `main` not `master`. To track this, fetch and then check out `main`.

## [1.2.0] - 2022-11-14
### Added
- Added `unset_logger`, `set_slog_logger` (behind `slog` feature) and `set_log_logger` (behind `log` feature)
- Expose `set_resolve_timeout` function.
- Expose `set_exponential_reconnect` function.

### Changed
- `set_logger` is deprecated and behind `slog` feature which is enabled by default

### Fixed
- Inet::Default now returns an ipv4 address of 0.0.0.0 instead of the previous value which was semantically incorrect.

## [1.1.0] - 2022-03-31
### Added
- Added new `early_access_min_tls_version` feature, which enables a `set_min_protocol_version` method on an `Ssl` object.

## [1.0.0] - 2022-03-29
### Added
- Added new `set_cloud_secure_connection_bundle` and `set_cloud_secure_connection_bundle_no_ssl_lib_init`
  functions using the functions Datastax defined in
  cassandra-cpp-driver version 2.16.0.
- Added new error codes `LIB_NO_TRACING_ID` and `SSL_CLOSED`
  using the codes Datastax defined in
  cassandra-cpp-driver version 2.16.0.

## [0.17.2] - 2022-03-09
### Fixed
- Fixed UB in `Inet::to_string`

## [0.17.1] - 2022-01-24
### Changed
- Move GitHub build to GitHub Actions (was previously Travis).

### Fixed
- Removed unused `decimal` dependency.

## [0.17.0] - 2021-05-17
### Changed
- Changed `Session::execute_batch` and `Session::execute_batch_with_payloads` to take only
  a reference to `Batch` rather than consuming it.

  This is a breaking change; to update your code, simply change `batch` to `&batch`
  in your argument list. If this causes an error `future cannot be sent between threads safely`
  because `&Batch` is `used across an await`, you need to introduce a `let` before the `await`
  as follows:
  ```rust
  let fut = session.execute_batch(&batch);
  let result = fut.await?
  ```

## [0.16.0] - 2021-03-10
### Added
- Exposes separate setters for collection types on `Tuple` and `UserType`. As such, the respective
  `set_collection` and `set_collection_by_name` on both types have been removed. `set_collection`
  becomes `set_set` and `set_collection_by_name` becomes `set_set_by_name`.
 - Added `Cluster::set_token_aware_routing_shuffle_replicas`.
- `ConstDataType::new_user_type` has been added, to allow the creation of a user data type
  from an existing data type.
- Added `Session::execute_with_payloads` and `Session::execute_batch_with_payloads` to allow getting
  custom payloads from query and batch executions.

### Breaking changes
- Extended the lifetime of a `CassResult` into a `Row`. This is a breaking
  change, and may require reworking the code to satisfy the lifetime
  requirement that the `CassResult` must live longer than the `Row`.
- `CassCollection::new` has been renamed to `CassCollection::with_capacity`, and `CassCollection::new` has
  been created, that no longer requires a capacity. This closely mirrors the API that the standard library
  collections expose, and that the `item_count` passed to `new` is merely a capacity hint for the purpose of
  optimization.
- `time::Duration` has been replaced with `std::time::Duration`.

### Changed
- Change various functions to avoid the extra overhead using an intermediate
  CString object.
- Switched to using `parking_lot::Mutex` instead of `std::sync::Mutex` for
  `CassFuture` coordination.
- Implemented `size_hint` on `ResultIterator`.
- Bumped versions of various dependencies.

### Fixed
 - `CassResult::set_paging_state_token` was implemented incorrectly, namely, it did nothing,
   and has instead been replaced with `CassResult::paging_state_token`.
 - `Statement::set_paging_state_token` has been changed to take a `&[u8]` instead of a `&str`,
   as a paging state token isn't necessarily utf8 encoded.

## [0.15.1] - 2020-06-02
### Added
- Conversion functions between `uuid::Uuid` and this library's `Uuid`.

### Changed
- `PreparedStatement` is now considered `Sync`, and can be shared across threads.

### Fixed
- Remove unnecessary `build.rs`, making it easier to build the crate.

## [0.15.0] - 2020-01-28
### Changed
- Drop support for futures 0.1, and implement `std::future` instead, allowing
  you to use this this library inside `async` functions, allowing anything that
  returns a `CassFuture` to be `await`ed.  This is a breaking change, and will
  require you to update your call-sites to either use `std::future`, or wrap
  them with a compatibility shim (e.g., `futures::compat`).

### Added
- Adds a new method, `Cluster.connect_async` that returns a future, allowing
  you to connect to the cluster without blocking the event loop.

## [0.14.1] - 2019-11-07
### Changed
- Add code example for SSL.
- Updated error-chain to 0.12.1 to avoid `Error` deprecation warnings.

### Fixed
- Provide missing doc comment, fix unused doc comment warnings.
- Fix type signature on `set_load_balance_dc_aware` so it can be used.

## [0.14.0] - 2019-01-22
### Added
- `Clone`, `Copy` and `PartialEq` traits in `Inet`
- Fields name and value support for `UserTypeIterator` (support for UDT)
- Extra bindings for `Row::get_by_name` and `Statement::bind_by_name`

### Changed
- `Debug` implementation for `Inet` now uses its `ToString` implementation

### Fixed
- `Value::get_inet` which would always return a zeroed `Inet`
- Dropping futures early could cause a segfault when using the system
  allocator (in Rust 1.32.0 or later).

## [0.13.2] - 2019-01-15
- Avoid possible segfaults, by returning `None` where possible, otherwise
  panicking. In particular, a collection field set to NULL now returns `None`
  rather than faulting.
- Make `SchemaMeta::get_keyspace_by_name` work (fix string handling bug).
- Allow using the `SetIterator` for lists and tuples. Previously these
  could not be enumerated at all!
- For convenience, support `bind()` for `List`s.

## [0.13.1] - 2019-01-08
- Fix `stmt!()` not working if `Statement` was not imported.

## [0.13.0] - 2018-12-04
- Added new set_local_address function using the function Datastax added in
  cassandra-cpp-driver version 2.10.0

## [0.12.0] - 2018-12-04
### Fixed
- No longer leaks all `CassResult`s.
### Changed
- Updated cassandra-cpp-sys to 0.12.
- Updated cassandra-cpp-driver to 2.10.0
- cql protocol version 2 is no longer supported.
- Breaking changes: The Cassandra WriteType UKNOWN is now called UNKNOWN
                    There is a new Cassandra error code LIB_EXECUTION_PROFILE_INVALID
                    There is a new Cassandra value type: DURATION
- `ResultIterator` now has a lifetime parameter. The underlying `CassResult` must live for at
  least as long as the iterator.
- `CassResult` is no longer `IntoIterator`; instead `&CassResult` is. You must change code
  like `for row in result` to `for row in &result` and ensure `result` lives long enough.

## [0.11.0] - 2018-04-26
- Remove the `AsInet` and `FromInet` traits, replacing them with suitable implementations of `From`.
- Fixed buggy IPv6 conversions.
- `Inet::cass_inet_init_v4` and `Inet::cass_inet_init_v6` no longer consume their arguments.
- `Tuple::set_inet()` now takes an `IpAddr` rather than a `SocketAddr`.
- Added wrapper for `cass_statement_set_request_timeout`.

## [0.10.2] - 2017-09-11
- Move to latest (0.11) version of `cassandra-cpp-sys` crate.

  There should be no external impact.

## [0.10.1] - 2017-08-30
- Remove unnecessary dependency on `ip` crate.
- Add `Copy`, `Clone`, `Hash` impls for all nullary enums.
- Specify correct `Send` and `Sync` markers for all C* types.

## [0.10.0] - 2017-08-03
The API changed significantly in version 0.10. Here is a summary of the main changes.
(Version 0.9 was skipped, for consistency with the `cassandra-cpp-sys` version number.)

Errors:

- The internal module `errors` and the underlying `cassandra-cpp-sys` crate are
  no longer exposed in the API.
  All necessary types are defined in this crate's root module.
- All errors are now reported consistently using a single newly-defined `Error` type.
  - The crate makes every effort to return an error rather than panicking.
  - `CassError`, `CassErrorResult`, and others are replaced by `Error` and
  `CassErrorCode`.
  - Several return types have changed from `T` to `Result<T, Error>`.

Futures:

- There is only a single future type, `CassFuture`, and it implements the
  Rust/Tokio [futures](https://docs.rs/futures) API. It interoperates smoothly
  with existing futures code.
  - `Future`, `CloseFuture`, `ResultFuture`, `PreparedFuture`, `SessionFuture`
    are all subsumed.
  - `wait` is replaced with `Future::wait`; other methods have standard analogues
    as well. See the [futures]((https://docs.rs/futures)) documentation for details.
  - Callbacks can no longer be set explicitly on a future; instead the normal
    futures mechanisms (e.g., `and_then`) should be used.

Values:

- The `Column` type is retired; instead use `Value`.
- Some `Value` getters have new names for consistency, e.g.,
  `get_flt` and `get_dbl` are now `get_f32` and `get_f64` respectively.
- `Value::get_string` now gets a `String`, not a `&str`; you can get a `&str` with `get_str`.
- The "magic" auto-converting `Row` getters `get_col` and `get_col_by_name` are renamed
  to `get` and `get_by_name` respectively. This is to avoid confusion with `get_column`, which is
  something else entirely (it gets a `Value` from a `Row`).
- Values have a new `is_null` method to allow retrieving null values.
- UUIDs now support `Eq` and `Ord`.

Miscellaneous types:

- Several types which wrapped `cassandra-cpp-sys` types now have enums of their
  own, complete with implementations of `Debug`, `Eq`, `PartialEq`, `Display`,
  and `FromStr`. This includes `BatchType`, `CassErrorCode`, `Consistency`,
  `LogLevel`, `SslVerifyFlag`, and `ValueType`.
- `CqlProtocol` is now simply an alias for an integer.
- Contact points are now expressed as a simple string in the driver's preferred format.
  `ContactPoints` is retired.

Other:

- Logging uses the `slog` crate. It is no longer possible to set your own logging
  callback, but you can set the `slog` logger.
- Internally, the code is cleaner and smaller and some tests have been added.

## [0.8.2] - 2017-06-29
First release of https://github.com/Metaswitch/cassandra-rs

- Fork package.
- Move examples to examples directory, then make several into Rust tests.
- Resolve all warnings.
- Fix various panics.
- Add `Eq` and `Ord` for `Uuid`.
- Add `is_null` support.

## [0.8.1] - 2016-12-13
Last release of https://github.com/tupshin/cassandra-rs

[Unreleased]: https://github.com/cassandra-rs/cassandra-rs/compare/4.1.0...HEAD
[4.1.0]: https://github.com/cassandra-rs/cassandra-rs/compare/4.0.0...4.1.0
[4.0.0]: https://github.com/cassandra-rs/cassandra-rs/compare/3.1.0...4.0.0
[3.1.0]: https://github.com/cassandra-rs/cassandra-rs/compare/3.0.2...3.1.0
[3.0.2]: https://github.com/cassandra-rs/cassandra-rs/compare/3.0.1...3.0.2
[3.0.1]: https://github.com/cassandra-rs/cassandra-rs/compare/3.0.0...3.0.1
[3.0.0]: https://github.com/cassandra-rs/cassandra-rs/compare/2.0.1...3.0.0
[2.0.1]: https://github.com/cassandra-rs/cassandra-rs/compare/2.0.0...2.0.1
[2.0.0]: https://github.com/cassandra-rs/cassandra-rs/compare/1.2.0...2.0.0
[1.2.0]: https://github.com/cassandra-rs/cassandra-rs/compare/1.1.0...1.2.0
[1.1.0]: https://github.com/cassandra-rs/cassandra-rs/compare/1.0.0...1.1.0
[1.0.0]: https://github.com/cassandra-rs/cassandra-rs/compare/0.17.2...1.0.0
[0.17.2]: https://github.com/cassandra-rs/cassandra-rs/compare/0.17.1...0.17.2
[0.17.1]: https://github.com/cassandra-rs/cassandra-rs/compare/0.17.0...0.17.1
[0.17.0]: https://github.com/cassandra-rs/cassandra-rs/compare/0.16.0...0.17.0
[0.16.0]: https://github.com/cassandra-rs/cassandra-rs/compare/0.15.1...0.16.0
[0.15.1]: https://github.com/cassandra-rs/cassandra-rs/compare/0.15.0...0.15.1
[0.15.0]: https://github.com/cassandra-rs/cassandra-rs/compare/0.14.0...0.15.0
[0.14.0]: https://github.com/cassandra-rs/cassandra-rs/compare/0.13.2...0.14.0
[0.13.2]: https://github.com/cassandra-rs/cassandra-rs/compare/0.13.1...0.13.2
[0.13.1]: https://github.com/cassandra-rs/cassandra-rs/compare/0.13.0...0.13.1
[0.13.0]: https://github.com/cassandra-rs/cassandra-rs/compare/0.12.0...0.13.0
[0.12.0]: https://github.com/cassandra-rs/cassandra-rs/compare/0.11.0...0.12.0
[0.11.0]: https://github.com/cassandra-rs/cassandra-rs/compare/0.10.2...0.11.0
[0.10.2]: https://github.com/cassandra-rs/cassandra-rs/compare/0.10.1...0.10.2
[0.10.1]: https://github.com/cassandra-rs/cassandra-rs/compare/0.10.0...0.10.1
[0.10.0]: https://github.com/cassandra-rs/cassandra-rs/compare/0.8.2...0.10.0
[0.8.2]: https://github.com/cassandra-rs/cassandra-rs/compare/0.8.1...0.8.2
[0.8.1]: https://github.com/cassandra-rs/cassandra-rs/tree/0.8.1
