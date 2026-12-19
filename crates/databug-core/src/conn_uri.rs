//! Reading a pasted connection string into the connection form's fields:
//! URIs (`postgres://user:pw@host:5432/db?sslmode=require`), JDBC URLs
//! (`jdbc:sqlserver://host:1433;databaseName=db`) and SQL Server's
//! `Server=…;Database=…` strings.

use crate::{DbKind, SslMode};

/// What a connection string says. Fields it doesn't mention are None.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ParsedUri {
    /// None when the scheme could be several engines (http, https).
    pub kind: Option<DbKind>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub user: Option<String>,
    pub password: Option<String>,
    pub database: Option<String>,
    pub ssl: Option<SslMode>,
    pub trust_server_cert: Option<bool>,
    /// The URI without its user and password, for the engines that keep a
    /// URI (MongoDB's carries options and the `+srv` lookup that host and
    /// port can't); None for `Server=…;` strings.
    pub without_credentials: Option<String>,
}

/// Whether `text` looks like a connection string rather than a host name.
pub fn looks_like_connection_string(text: &str) -> bool {
    let t = text.trim();
    t.contains("://") || (t.contains('=') && t.contains(';')) || t.to_ascii_lowercase().starts_with("jdbc:")
}

/// Parse a pasted connection string, or None if it isn't one.
pub fn parse_connection_string(text: &str) -> Option<ParsedUri> {
    let t = text.trim();
    if !t.contains("://") {
        return if t.contains('=') && t.contains(';') { parse_ado(t) } else { None };
    }
    let (scheme, rest) = t.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    let scheme = scheme.strip_prefix("jdbc:").unwrap_or(&scheme);
    let mut out = ParsedUri { kind: kind_for_scheme(scheme), ..Default::default() };
    if scheme == "rediss" {
        out.ssl = Some(SslMode::Require);
    }
    // JDBC SQL Server puts its properties after `;`, the others after `?`
    let (main, props) = match rest.split_once(';') {
        Some((m, p)) if scheme == "sqlserver" => (m, Some(p)),
        _ => (rest, None),
    };
    let (main, query) = match main.split_once('?') {
        Some((m, q)) => (m, Some(q)),
        None => (main, None),
    };
    let (authority, path) = match main.split_once('/') {
        Some((a, p)) => (a, Some(p)),
        None => (main, None),
    };
    // user:password@host — the password may itself hold '@' when not encoded
    let (userinfo, hostport) = match authority.rsplit_once('@') {
        Some((u, h)) => (Some(u), h),
        None => (None, authority),
    };
    if let Some(u) = userinfo {
        let (user, pw) = match u.split_once(':') {
            Some((a, b)) => (a, Some(b)),
            None => (u, None),
        };
        out.user = Some(decode(user)).filter(|s| !s.is_empty());
        out.password = pw.map(decode);
    }
    // several hosts (a replica set): keep the first
    let first = hostport.split(',').next().unwrap_or_default();
    let (host, port) = split_host_port(first);
    out.host = Some(host).filter(|h| !h.is_empty());
    out.port = port;
    if let Some(db) = path.map(|p| p.trim_end_matches('/')).filter(|p| !p.is_empty()) {
        out.database = Some(decode(db));
    }
    for (k, v) in query.into_iter().flat_map(|q| q.split('&')).chain(props.into_iter().flat_map(|p| p.split(';'))).filter_map(|kv| kv.split_once('=')) {
        apply_option(&mut out, &k.to_ascii_lowercase(), &decode(v));
    }
    // the credentials go in the user and password fields
    out.without_credentials = Some(match userinfo {
        Some(u) => t.replacen(&format!("{u}@"), "", 1),
        None => t.to_string(),
    });
    Some(out)
}

/// SQL Server's `Server=tcp:host,1433;Database=db;User ID=u;Password=p;Encrypt=True`.
fn parse_ado(t: &str) -> Option<ParsedUri> {
    let mut out = ParsedUri { kind: Some(DbKind::MsSql), ..Default::default() };
    let mut any = false;
    for part in t.split(';') {
        let Some((k, v)) = part.split_once('=') else { continue };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().trim_matches(|c| c == '"' || c == '\'').to_string());
        match k.as_str() {
            "server" | "data source" | "address" | "addr" | "network address" => {
                let v = v.strip_prefix("tcp:").unwrap_or(&v);
                // host,port or host\instance
                let (host, port) = match v.split_once(',') {
                    Some((h, p)) => (h.to_string(), p.trim().parse().ok()),
                    None => (v.to_string(), None),
                };
                out.host = Some(host);
                out.port = port;
                any = true;
            }
            "database" | "initial catalog" => out.database = Some(v),
            "user id" | "uid" | "user" | "username" => out.user = Some(v),
            "password" | "pwd" => out.password = Some(v),
            k => apply_option(&mut out, k, &v),
        }
    }
    any.then_some(out)
}

fn apply_option(out: &mut ParsedUri, key: &str, value: &str) {
    let on = matches!(value.to_ascii_lowercase().as_str(), "true" | "yes" | "1" | "required" | "require" | "strict" | "mandatory");
    match key {
        "sslmode" | "ssl-mode" | "ssl_mode" => {
            out.ssl = match value.to_ascii_lowercase().replace('_', "-").as_str() {
                "disable" | "disabled" => Some(SslMode::Disable),
                "allow" | "prefer" | "preferred" => Some(SslMode::Prefer),
                "require" | "required" => Some(SslMode::Require),
                "verify-ca" => Some(SslMode::VerifyCa),
                "verify-full" | "verify-identity" => Some(SslMode::VerifyFull),
                _ => out.ssl,
            }
        }
        "ssl" | "tls" | "usessl" | "encrypt" => out.ssl = Some(if on { SslMode::Require } else { SslMode::Disable }),
        "trustservercertificate" => out.trust_server_cert = Some(on),
        "user" | "username" => out.user = Some(value.to_string()),
        "password" => out.password = Some(value.to_string()),
        "database" | "databasename" | "dbname" => out.database = Some(value.to_string()),
        _ => {}
    }
}

fn kind_for_scheme(scheme: &str) -> Option<DbKind> {
    Some(match scheme {
        "postgres" | "postgresql" | "pgsql" => DbKind::Postgres,
        "cockroachdb" | "cockroach" => DbKind::CockroachDb,
        "mysql" | "mariadb" | "mysqlx" => DbKind::MySql,
        "sqlserver" | "mssql" => DbKind::MsSql,
        "redis" | "rediss" => DbKind::Redis,
        "mongodb" | "mongodb+srv" => DbKind::MongoDb,
        "clickhouse" => DbKind::ClickHouse,
        "couchdb" => DbKind::CouchDb,
        "oracle" => DbKind::Oracle,
        "db2" => DbKind::Db2,
        "cassandra" => DbKind::Cassandra,
        "questdb" => DbKind::QuestDb,
        "timescaledb" => DbKind::TimescaleDb,
        _ => return None,
    })
}

/// `host`, `host:5432` or `[::1]:5432`.
fn split_host_port(s: &str) -> (String, Option<u16>) {
    if let Some(rest) = s.strip_prefix('[') {
        let (h, after) = rest.split_once(']').unwrap_or((rest, ""));
        return (h.to_string(), after.strip_prefix(':').and_then(|p| p.parse().ok()));
    }
    match s.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() => (h.to_string(), p.parse().ok()),
        _ => (s.to_string(), None),
    }
}

/// Undo %XX escapes (passwords with special characters are encoded).
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn postgres_uris() {
        let p = parse_connection_string(concat!("postgresql://postgres.abcdefgh:", "s3cr%40t@aws-0-us-east-1.pooler.supabase.com:5432/postgres?sslmode=require")).unwrap();
        assert_eq!(p.kind, Some(DbKind::Postgres));
        assert_eq!(p.host.as_deref(), Some("aws-0-us-east-1.pooler.supabase.com"));
        assert_eq!(p.port, Some(5432));
        assert_eq!(p.user.as_deref(), Some("postgres.abcdefgh"));
        assert_eq!(p.password.as_deref(), Some("s3cr@t"));
        assert_eq!(p.database.as_deref(), Some("postgres"));
        assert_eq!(p.ssl, Some(SslMode::Require));
        let p = parse_connection_string("jdbc:postgresql://db.local/shop?user=app&password=pw").unwrap();
        assert_eq!((p.host.as_deref(), p.port, p.user.as_deref(), p.password.as_deref(), p.database.as_deref()), (Some("db.local"), None, Some("app"), Some("pw"), Some("shop")));
        let p = parse_connection_string("postgres://u@[::1]:6543/x").unwrap();
        assert_eq!((p.host.as_deref(), p.port), (Some("::1"), Some(6543)));
    }

    #[test]
    fn other_engines() {
        let p = parse_connection_string(concat!("mysql://root:", "pw@127.0.0.1:3307/app")).unwrap();
        assert_eq!((p.kind, p.port, p.database.as_deref()), (Some(DbKind::MySql), Some(3307), Some("app")));
        let p = parse_connection_string(concat!("rediss://default:", "pw@cache.example.com:6380/0")).unwrap();
        assert_eq!((p.kind, p.ssl, p.user.as_deref(), p.password.as_deref()), (Some(DbKind::Redis), Some(SslMode::Require), Some("default"), Some("pw")));
        let p = parse_connection_string("jdbc:sqlserver://sql.example.com:1433;databaseName=store;user=sa;password=pw;encrypt=true;trustServerCertificate=true").unwrap();
        assert_eq!((p.kind, p.host.as_deref(), p.port, p.database.as_deref(), p.user.as_deref(), p.password.as_deref(), p.ssl, p.trust_server_cert), (Some(DbKind::MsSql), Some("sql.example.com"), Some(1433), Some("store"), Some("sa"), Some("pw"), Some(SslMode::Require), Some(true)));
        let p = parse_connection_string("Server=tcp:myserver.database.windows.net,1433;Initial Catalog=store;User ID=admin;Password=pw;Encrypt=True;").unwrap();
        assert_eq!((p.kind, p.host.as_deref(), p.port, p.database.as_deref(), p.user.as_deref(), p.ssl), (Some(DbKind::MsSql), Some("myserver.database.windows.net"), Some(1433), Some("store"), Some("admin"), Some(SslMode::Require)));
    }

    #[test]
    fn mongodb_keeps_its_uri_without_credentials() {
        let p = parse_connection_string(concat!("mongodb+srv://me:", "pw@cluster0.example.net/app?retryWrites=true&w=majority")).unwrap();
        assert_eq!(p.kind, Some(DbKind::MongoDb));
        assert_eq!((p.user.as_deref(), p.password.as_deref(), p.database.as_deref()), (Some("me"), Some("pw"), Some("app")));
        assert_eq!(p.without_credentials.as_deref(), Some("mongodb+srv://cluster0.example.net/app?retryWrites=true&w=majority"));
        let p = parse_connection_string("mongodb://h1:27017,h2:27017/?replicaSet=rs0").unwrap();
        assert_eq!((p.host.as_deref(), p.port), (Some("h1"), Some(27017)));
    }

    #[test]
    fn plain_hosts_are_not_connection_strings() {
        for s in ["localhost", "db.example.com", "10.0.0.5", "my-host:5432"] {
            assert!(!looks_like_connection_string(s), "{s}");
            assert!(parse_connection_string(s).is_none(), "{s}");
        }
        assert!(looks_like_connection_string("postgres://x"));
        assert_eq!(parse_connection_string("https://couch.example.com").unwrap().kind, None);
    }
}
