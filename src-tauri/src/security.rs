//! URL / origin 安全判定：纯函数，无 Tauri 依赖。
//! 对应 Electron 版的 `lib/security.js`，断言见本文件 `#[cfg(test)]`。

use url::Url;

/// 应用自身的域名：允许在窗口内导航。
pub const ALLOWED_APP_HOSTS: [&str; 2] = ["web.oopz.cn", "oopz.cn"];

/// 交给系统浏览器处理的协议白名单。
/// `file:` / `smb:` / 自定义 scheme 一律拒绝（`open` 会真的去执行它们）。
pub const ALLOWED_EXTERNAL_PROTOCOLS: [&str; 4] = ["http", "https", "mailto", "tel"];

pub fn parse_url(input: &str) -> Option<Url> {
    Url::parse(input).ok()
}

fn host_allowed(url: &Url) -> bool {
    url.host_str()
        .is_some_and(|host| ALLOWED_APP_HOSTS.contains(&host))
}

/// 只有 https + 白名单域名才允许留在应用窗口内（精确匹配 hostname）。
pub fn is_allowed_app_url(input: &str) -> bool {
    parse_url(input).is_some_and(|url| url.scheme() == "https" && host_allowed(&url))
}

/// 可以交给系统浏览器（或系统邮件/电话）打开的 URL。
pub fn is_allowed_external_url(input: &str) -> bool {
    parse_url(input)
        .is_some_and(|url| ALLOWED_EXTERNAL_PROTOCOLS.contains(&url.scheme()))
}

/// 权限/媒体采集请求的来源是否可信。origin 可能是 `https://web.oopz.cn`
/// 或完整 URL，两者都能解析。
pub fn is_trusted_origin(origin: &str) -> bool {
    parse_url(origin).is_some_and(|url| url.scheme() == "https" && host_allowed(&url))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(name: &str, actual: bool, expected: bool) {
        assert_eq!(actual, expected, "{name}");
    }

    #[test]
    fn app_navigation_whitelist() {
        check("https://web.oopz.cn 应允许", is_allowed_app_url("https://web.oopz.cn"), true);
        check(
            "子路径/参数/哈希应允许",
            is_allowed_app_url("https://web.oopz.cn/room/123?a=1#b"),
            true,
        );
        check("apex 域应允许", is_allowed_app_url("https://oopz.cn/"), true);
        check("http 应拒绝", is_allowed_app_url("http://web.oopz.cn"), false);
        check(
            "后缀欺骗应拒绝",
            is_allowed_app_url("https://web.oopz.cn.evil.com"),
            false,
        );
        check(
            "前缀欺骗应拒绝",
            is_allowed_app_url("https://evil.com/?web.oopz.cn"),
            false,
        );
        check("file: 应拒绝", is_allowed_app_url("file:///Users/x/offline.html"), false);
        check("javascript: 应拒绝", is_allowed_app_url("javascript:alert(1)"), false);
        check("空值应拒绝", is_allowed_app_url(""), false);
    }

    #[test]
    fn external_protocol_whitelist() {
        check(
            "https 外链应允许",
            is_allowed_external_url("https://example.com/a"),
            true,
        );
        check("mailto 应允许", is_allowed_external_url("mailto:a@b.com"), true);
        check("tel 应允许", is_allowed_external_url("tel:+8610000"), true);
        check("file: 应拒绝", is_allowed_external_url("file:///etc/passwd"), false);
        check("smb: 应拒绝", is_allowed_external_url("smb://host/share"), false);
        check(
            "javascript: 应拒绝",
            is_allowed_external_url("javascript:alert(1)"),
            false,
        );
        check("自定义 scheme 应拒绝", is_allowed_external_url("oopz://room/1"), false);
    }

    #[test]
    fn trusted_origins() {
        for origin in [
            "https://web.oopz.cn",
            "https://oopz.cn",
            "https://web.oopz.cn/room/1",
        ] {
            check(origin, is_trusted_origin(origin), true);
        }
        for origin in [
            "",
            "http://web.oopz.cn",
            "https://web.oopz.cn.evil.com",
            "https://evil.com/?web.oopz.cn",
            "file:///Users/x/offline.html",
        ] {
            check(origin, is_trusted_origin(origin), false);
        }
    }
}
