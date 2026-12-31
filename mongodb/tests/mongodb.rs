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
use opendal_core::ErrorKind;
use opendal_core::Operator;
use opendal_core::Result;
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

#[tokio::test]
#[ignore = "requires a running MongoDB server (OPENDAL_MONGODB_CONNECTION_STRING)"]
async fn test_live_env_configuration_roundtrip() -> Result<()> {
    let config = mongodb_env_config();
    let get = |key: &str| {
        config
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.clone())
            .unwrap()
    };
    let conn = get("connection_string");
    let base_database = get("database");
    let database = format!("{base_database}_test_{}", ObjectId::new().to_hex());
    let collection = get("collection");
    let root = get("root");
    let key_field = get("key_field");
    let value_field = get("value_field");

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
    let expected_root = if root == "/" {
        "/".to_string()
    } else {
        format!("/{}/", root.trim_matches('/'))
    };
    assert_eq!(op.info().root(), expected_root);
    assert_eq!(op.info().name(), format!("{database}/{collection}"));

    let path = format!("nested/env-{}.txt", ObjectId::new().to_hex());
    let payload = b"mongodb-env-config-roundtrip";
    assert_eq!(
        op.stat(&path).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );
    op.write(&path, payload.as_slice()).await?;
    let meta = op.stat(&path).await?;
    assert_eq!(meta.mode(), EntryMode::FILE);
    assert_eq!(meta.content_length(), payload.len() as u64);
    assert_eq!(
        op.read(&path).await?.to_bytes().as_ref(),
        payload.as_slice()
    );

    let updated = b"mongodb-env-config-updated";
    op.write(&path, updated.as_slice()).await?;
    assert_eq!(
        op.read(&path).await?.to_bytes().as_ref(),
        updated.as_slice()
    );

    let client = mongodb::Client::with_uri_str(&conn).await.unwrap();
    let db = client.database(&database);
    let coll = db.collection::<Document>(&collection);
    let expected_key = format!("{}{}", &expected_root[1..], path);
    let stored = coll
        .find_one(doc! { key_field.as_str(): &expected_key })
        .await
        .unwrap()
        .expect("operator write must use the configured key field and root");
    assert_eq!(
        stored
            .get_binary_generic(value_field.as_str())
            .unwrap()
            .as_slice(),
        updated.as_slice()
    );

    op.delete(&path).await?;
    assert_eq!(
        op.stat(&path).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );
    assert_eq!(coll.count_documents(doc! {}).await.unwrap(), 0);
    db.drop().await.unwrap();
    Ok(())
}
