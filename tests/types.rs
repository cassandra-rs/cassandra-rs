mod help;

use cassandra_cpp::SslTlsVersion;
use cassandra_cpp::*;

#[tokio::test]
async fn test_using_consistency() -> Result<()> {
    let session = help::create_test_session().await;
    let mut statement = session.statement("select 1 + 1;");
    statement.set_consistency(Consistency::LOCAL_ONE)?;
    statement.set_serial_consistency(Consistency::SERIAL)?;

    let mut batch = session.batch(BatchType::LOGGED);
    batch.add_statement(statement)?;
    batch.set_consistency(Consistency::TWO)?;
    batch.set_serial_consistency(Consistency::LOCAL_SERIAL)?;

    Ok(())
}

#[test]
fn test_parsing_printing_consistency() {
    let all = Consistency::variants();

    for c in all {
        let s = c.to_string();
        let c2: Consistency = s
            .parse()
            .unwrap_or_else(|_| panic!("Failed on {:?} as {}", c, s));
        assert_eq!(c2, *c, "with intermediate {}", s);
    }

    // Just a few spot checks to confirm the formatting hasn't regressed
    // or changed unexpectedly.
    assert_eq!(Consistency::LOCAL_QUORUM.to_string(), "LOCAL_QUORUM");
    assert_eq!(format!("{}", Consistency::LOCAL_QUORUM), "LOCAL_QUORUM");
    assert_eq!("THREE".parse::<Consistency>().unwrap(), Consistency::THREE);
    let _ = "INVALID"
        .parse::<Consistency>()
        .expect_err("Should have failed to parse");
}

#[test]
fn test_using_loglevel() {
    set_level(LogLevel::DISABLED);
    set_level(LogLevel::DEBUG);

    assert!(LogLevel::DEBUG > LogLevel::WARN);
    assert!(LogLevel::WARN > LogLevel::CRITICAL);
}

#[test]
fn test_parsing_printing_loglevel() {
    for v in LogLevel::variants() {
        let s = v.to_string();
        let v2: LogLevel = s
            .parse()
            .unwrap_or_else(|_| panic!("Failed on {:?} as {}", v, s));
        assert_eq!(v2, *v, "with intermediate {}", s);
    }

    // Just a few spot checks to confirm the formatting hasn't regressed
    // or changed unexpectedly.
    assert_eq!(LogLevel::INFO.to_string(), "INFO");
    assert_eq!(format!("{}", LogLevel::WARN), "WARN");
    assert_eq!("ERROR".parse::<LogLevel>().unwrap(), LogLevel::ERROR);
    let _ = "INVALID"
        .parse::<LogLevel>()
        .expect_err("Should have failed to parse");
}

#[test]
#[allow(deprecated)] // PEER_IDENTITY_DNS must still work.
fn test_using_ssl_verify_flags() {
    let mut ssl = Ssl::default();
    ssl.set_verify_flags(&[]);
    ssl.set_verify_flags(&[SslVerifyFlag::NONE]);
    ssl.set_verify_flags(&[SslVerifyFlag::PEER_CERT]);
    ssl.set_verify_flags(&[SslVerifyFlag::PEER_IDENTITY_DNS, SslVerifyFlag::PEER_CERT]);
}

#[test]
#[allow(deprecated)] // PEER_IDENTITY_DNS must still work.
fn test_parsing_printing_ssl_verify_flags() {
    for v in SslVerifyFlag::variants() {
        let s = v.to_string();
        let v2: SslVerifyFlag = s
            .parse()
            .unwrap_or_else(|_| panic!("Failed on {:?} as {}", v, s));
        assert_eq!(v2, *v, "with intermediate {}", s);
    }

    // Just a few spot checks to confirm the formatting hasn't regressed
    // or changed unexpectedly.
    assert_eq!(
        SslVerifyFlag::PEER_IDENTITY_DNS.to_string(),
        "PEER_IDENTITY_DNS"
    );
    assert_eq!(format!("{}", SslVerifyFlag::PEER_CERT), "PEER_CERT");
    assert_eq!(
        "NONE".parse::<SslVerifyFlag>().unwrap(),
        SslVerifyFlag::NONE
    );
    let _ = "INVALID"
        .parse::<SslVerifyFlag>()
        .expect_err("Should have failed to parse");
}

#[test]
fn test_using_cql_protocol_version() {
    let mut cluster = Cluster::default();
    // Test that switching protocols works, the choice of version 3 and 4 is arbitrary.
    cluster.set_protocol_version(4).unwrap();
    cluster.set_protocol_version(3).unwrap();
}

#[test]
fn test_parsing_printing_batch_type() {
    for v in BatchType::variants() {
        let s = v.to_string();
        let v2: BatchType = s
            .parse()
            .unwrap_or_else(|_| panic!("Failed on {:?} as {}", v, s));
        assert_eq!(v2, *v, "with intermediate {}", s);
    }

    // Just a few spot checks to confirm the formatting hasn't regressed
    // or changed unexpectedly.
    assert_eq!(BatchType::LOGGED.to_string(), "LOGGED");
    assert_eq!(format!("{}", BatchType::UNLOGGED), "UNLOGGED");
    assert_eq!("COUNTER".parse::<BatchType>().unwrap(), BatchType::COUNTER);
    let _ = "INVALID"
        .parse::<BatchType>()
        .expect_err("Should have failed to parse");
}

#[test]
fn test_using_min_tls_version() {
    let mut ssl = Ssl::default();
    ssl.set_min_protocol_version(SslTlsVersion::TLS1)
        .expect("Failed to set TLS Version");
    ssl.set_min_protocol_version(SslTlsVersion::TLS1_1)
        .expect("Failed to set TLS Version");
    ssl.set_min_protocol_version(SslTlsVersion::TLS1_2)
        .expect("Failed to set TLS Version");
    ssl.set_min_protocol_version(SslTlsVersion::TLS1_3)
        .expect("Failed to set TLS Version");
}

#[test]
fn test_load_balance_dc_aware_empty_local_dc() {
    let mut cluster = Cluster::default();
    cluster
        .set_load_balance_dc_aware("", 0, false)
        .expect("An empty local DC should select the DC of the first connected node");
}

#[test]
fn test_histogram_refresh_interval() {
    let mut cluster = Cluster::default();
    cluster
        .set_histogram_refresh_interval(std::time::Duration::ZERO)
        .expect_err("A zero refresh interval should be rejected");
    cluster
        .set_histogram_refresh_interval(std::time::Duration::from_secs(1))
        .expect("Failed to set the histogram refresh interval");
    // 2^32 ms must not wrap to zero, which the driver would reject.
    cluster
        .set_histogram_refresh_interval(std::time::Duration::from_millis(1 << 32))
        .expect("A long refresh interval should be capped, not wrapped");
}

#[tokio::test]
async fn test_histogram_refresh() -> Result<()> {
    let mut cluster = Cluster::default();
    cluster.set_contact_points("127.0.0.1")?;
    cluster.set_load_balance_round_robin();
    cluster.set_constant_reconnect(std::time::Duration::from_millis(500));
    cluster.set_histogram_refresh_interval(std::time::Duration::from_millis(500))?;
    let session = cluster.connect().await?;

    for _ in 0..5 {
        session
            .execute("SELECT release_version FROM system.local")
            .await?;
    }
    // After the interval, the next snapshot covers the queries above.
    tokio::time::sleep(std::time::Duration::from_millis(600)).await;
    assert!(session.get_metrics().max_us > 0);

    // After another interval with no queries, the next snapshot is empty.
    tokio::time::sleep(std::time::Duration::from_millis(600)).await;
    assert_eq!(session.get_metrics().max_us, 0);
    Ok(())
}

#[test]
fn test_data_type_names() -> Result<()> {
    let mut udt = DataType::new_udt(2);
    udt.set_type_name("address")?;
    udt.set_keyspace("examples")?;
    udt.add_sub_value_type_by_name("street", ValueType::TEXT)?;
    udt.add_sub_value_type_by_name("zip", ValueType::INT)?;
    assert_eq!(udt.get_type(), ValueType::UDT);
    assert_eq!(udt.type_name()?, "address");
    assert_eq!(udt.keyspace()?, "examples");
    assert_eq!(udt.sub_type_count(), 2);
    assert_eq!(udt.sub_type_name(1)?, "zip");
    assert!(udt.sub_type_name(2).is_err());
    assert!(udt.sub_data_type_by_name("street").is_some());
    assert!(udt.sub_data_type_by_name("missing").is_none());
    assert!(udt.sub_data_type(5).is_none());
    assert!(udt.class_name().is_err());
    Ok(())
}

#[test]
fn test_exponential_reconnect() {
    let mut cluster = Cluster::default();
    cluster
        .set_exponential_reconnect(
            std::time::Duration::from_secs(1),
            std::time::Duration::from_secs(60),
        )
        .expect("Failed to set the reconnection policy");
    cluster
        .set_exponential_reconnect(
            std::time::Duration::from_secs(60),
            std::time::Duration::from_secs(1),
        )
        .expect_err("A maximum delay below the base delay should be rejected");
}

#[test]
fn test_parsing_printing_tls_version() {
    for v in SslTlsVersion::variants() {
        let s = v.to_string();
        assert_eq!(s.parse::<SslTlsVersion>().unwrap(), *v);
    }
    assert_eq!(SslTlsVersion::TLS1_2.to_string(), "TLS1_2");
}
