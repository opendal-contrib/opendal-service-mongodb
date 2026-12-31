// Licensed to the Apache Software Foundation (ASF) under one
// or more contributor license agreements.  See the NOTICE file
// distributed with this work for additional information
// regarding copyright ownership.  The ASF licenses this file
// to you under the Apache License, Version 2.0 (the
// "License"); you may not use this file except in compliance
// with the License.  You may obtain a copy of the License at
//
//   http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing,
// software distributed under the License is distributed on an
// "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
// KIND, either express or implied.  See the License for the
// specific language governing permissions and limitations
// under the License.

use mongodb::bson::Document;
use mongodb::bson::doc;
use mongodb::bson::oid::ObjectId;
use opendal_core::EntryMode;
use opendal_core::Error;
use opendal_core::ErrorKind;
use opendal_core::Operator;
use opendal_core::Result;
use opendal_core::raw::normalize_root;
use opendal_service_mongodb::Mongodb;

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .filter(|value| !value.is_empty() && value != "__OPENDAL_TEST_UNSET__")
        .unwrap_or_else(|| default.to_string())
}

fn mongodb_env_config() -> Vec<(String, String)> {
    let defaults = [
        ("connection_string", "mongodb://127.0.0.1:27017"),
        ("database", "demo"),
        ("collection", "demo"),
        ("root", "/"),
        ("key_field", "key"),
        ("value_field", "value"),
    ];
    defaults
        .into_iter()
        .map(|(key, default)| {
            let env_name = format!("OPENDAL_MONGODB_{}", key.to_ascii_uppercase());
            (key.to_string(), env_or(&env_name, default))
        })
        .collect()
}

fn config_value(config: &[(String, String)], key: &str) -> Result<String> {
    config
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.clone())
        .ok_or_else(|| error(format!("missing MongoDB test config key {key}")))
}

fn ensure(condition: bool, message: impl Into<String>) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(error(message))
    }
}

fn error(message: impl Into<String>) -> Error {
    Error::new(ErrorKind::Unexpected, message)
}

fn mongo_error(err: mongodb::error::Error) -> Error {
    error("mongodb test error").set_source(err)
}

fn get_nested_binary<'a>(doc: &'a Document, field_path: &str) -> Option<&'a Vec<u8>> {
    let mut segments = field_path.split('.');
    let mut current = doc;
    let mut segment = segments.next()?;
    for next in segments {
        current = current.get_document(segment).ok()?;
        segment = next;
    }
    current.get_binary_generic(segment).ok()
}

async fn cleanup_database(conn: &str, database: &str) -> Result<()> {
    let client = mongodb::Client::with_uri_str(conn)
        .await
        .map_err(mongo_error)?;
    client
        .database(database)
        .drop()
        .await
        .map_err(mongo_error)?;
    Ok(())
}

async fn run_env_configuration_roundtrip(
    config: Vec<(String, String)>,
    conn: String,
    database: String,
) -> Result<()> {
    let collection = config_value(&config, "collection")?;
    let root = config_value(&config, "root")?;
    let key_field = config_value(&config, "key_field")?;
    let value_field = config_value(&config, "value_field")?;

    for probe in ["/", "a//./b", "/a//./b/"] {
        let probe_config = config
            .iter()
            .cloned()
            .map(|(key, value)| {
                if key == "root" {
                    (key, probe.to_string())
                } else {
                    (key, value)
                }
            })
            .collect::<Vec<_>>();
        let probe_op = Operator::from_iter::<Mongodb>(probe_config)?;
        ensure(
            probe_op.info().root() == normalize_root(probe),
            format!("unexpected normalized root for {probe}"),
        )?;
    }

    let expected_root = normalize_root(&root);
    let config = config
        .into_iter()
        .map(|(key, value)| {
            if key == "database" {
                (key, database.clone())
            } else {
                (key, value)
            }
        })
        .collect::<Vec<_>>();
    let op = Operator::from_iter::<Mongodb>(config)?;
    ensure(
        op.info().root() == expected_root,
        format!("unexpected operator root for {root}"),
    )?;
    ensure(
        op.info().name() == format!("{database}/{collection}"),
        "operator name must reflect configured database and collection",
    )?;

    let path = format!("nested/env-{}.txt", ObjectId::new().to_hex());
    let payload = b"mongodb-env-config-roundtrip";
    match op.stat(&path).await {
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => return Err(err),
        Ok(_) => return Err(error("stat of a missing path must return NotFound")),
    }
    op.write(&path, payload.as_slice()).await?;
    let meta = op.stat(&path).await?;
    ensure(
        meta.mode() == EntryMode::FILE,
        "stat mode must be FILE after write",
    )?;
    ensure(
        meta.content_length() == payload.len() as u64,
        "stat length must match written payload",
    )?;
    let stored = op.read(&path).await?.to_bytes();
    ensure(
        stored.as_ref() == payload.as_slice(),
        "read must return the written payload",
    )?;

    let updated = b"mongodb-env-config-updated";
    op.write(&path, updated.as_slice()).await?;
    let stored = op.read(&path).await?.to_bytes();
    ensure(
        stored.as_ref() == updated.as_slice(),
        "read must return the updated payload",
    )?;

    let client = mongodb::Client::with_uri_str(&conn)
        .await
        .map_err(mongo_error)?;
    let db = client.database(&database);
    let coll = db.collection::<Document>(&collection);
    let expected_key = format!("{}{}", &expected_root[1..], path);
    let document = coll
        .find_one(doc! { key_field.as_str(): &expected_key })
        .await
        .map_err(mongo_error)?
        .ok_or_else(|| error("operator write must use the configured key field and root"))?;
    let value = get_nested_binary(&document, &value_field).ok_or_else(|| {
        error(format!(
            "configured value field {value_field} must contain a generic binary value"
        ))
    })?;
    ensure(
        value.as_slice() == updated.as_slice(),
        "nested BSON value must match the updated payload",
    )?;

    op.delete(&path).await?;
    match op.stat(&path).await {
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => return Err(err),
        Ok(_) => return Err(error("stat after delete must return NotFound")),
    }
    let remaining = coll.count_documents(doc! {}).await.map_err(mongo_error)?;
    ensure(
        remaining == 0,
        format!("expected an empty test collection after delete, found {remaining} documents"),
    )?;
    Ok(())
}

#[tokio::test]
#[ignore = "requires a running MongoDB server (OPENDAL_MONGODB_CONNECTION_STRING)"]
async fn test_live_env_configuration_roundtrip() -> Result<()> {
    let config = mongodb_env_config();
    let conn = config_value(&config, "connection_string")?;
    let base_database = config_value(&config, "database")?;
    let database = format!("{base_database}_test_{}", ObjectId::new().to_hex());

    let result = run_env_configuration_roundtrip(config, conn.clone(), database.clone()).await;
    let cleanup = cleanup_database(&conn, &database).await;
    match (result, cleanup) {
        (Err(err), _) => Err(err),
        (Ok(()), Err(err)) => Err(err),
        (Ok(()), Ok(())) => Ok(()),
    }
}
