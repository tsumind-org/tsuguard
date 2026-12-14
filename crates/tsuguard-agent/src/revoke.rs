//! Hướng dẫn thu hồi theo nhà cung cấp (P4a): chỉ là LIÊN KẾT tới trang chính thức của nhà cung cấp, cố định trong mã.
//! Giao diện chỉ gửi `id` nhà cung cấp; URL không bao giờ đến từ dữ liệu cảnh báo hay từ client (chống mở URL tuỳ ý).

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Guide {
    pub id: &'static str,
    pub provider: &'static str,
    pub url: &'static str,
}

/// (tiền tố mã luật, hướng dẫn). Tiền tố dài/cụ thể đặt trước.
const GUIDES: &[(&[&str], Guide)] = &[
    (
        &["github"],
        Guide {
            id: "github",
            provider: "GitHub",
            url: "https://github.com/settings/tokens",
        },
    ),
    (
        &["gitlab"],
        Guide {
            id: "gitlab",
            provider: "GitLab",
            url: "https://gitlab.com/-/user_settings/personal_access_tokens",
        },
    ),
    (
        &["aws", "tsuguard-aws"],
        Guide {
            id: "aws",
            provider: "AWS",
            url: "https://console.aws.amazon.com/iam/home#/security_credentials",
        },
    ),
    (
        &["gcp", "google"],
        Guide {
            id: "google-cloud",
            provider: "Google Cloud",
            url: "https://console.cloud.google.com/apis/credentials",
        },
    ),
    (
        &["azure", "tsuguard-azure"],
        Guide {
            id: "azure",
            provider: "Microsoft Azure",
            url: "https://portal.azure.com/",
        },
    ),
    (
        &["openai"],
        Guide {
            id: "openai",
            provider: "OpenAI",
            url: "https://platform.openai.com/api-keys",
        },
    ),
    (
        &["anthropic"],
        Guide {
            id: "anthropic",
            provider: "Anthropic",
            url: "https://console.anthropic.com/settings/keys",
        },
    ),
    (
        &["stripe"],
        Guide {
            id: "stripe",
            provider: "Stripe",
            url: "https://dashboard.stripe.com/apikeys",
        },
    ),
    (
        &["slack"],
        Guide {
            id: "slack",
            provider: "Slack",
            url: "https://api.slack.com/apps",
        },
    ),
    (
        &["cloudflare"],
        Guide {
            id: "cloudflare",
            provider: "Cloudflare",
            url: "https://dash.cloudflare.com/profile/api-tokens",
        },
    ),
    (
        &["npm"],
        Guide {
            id: "npm",
            provider: "npm",
            url: "https://docs.npmjs.com/revoking-access-tokens",
        },
    ),
    (
        &["pypi"],
        Guide {
            id: "pypi",
            provider: "PyPI",
            url: "https://pypi.org/manage/account/token/",
        },
    ),
    (
        &["huggingface"],
        Guide {
            id: "huggingface",
            provider: "Hugging Face",
            url: "https://huggingface.co/settings/tokens",
        },
    ),
    (
        &["digitalocean"],
        Guide {
            id: "digitalocean",
            provider: "DigitalOcean",
            url: "https://cloud.digitalocean.com/account/api/tokens",
        },
    ),
    (
        &["sendgrid"],
        Guide {
            id: "sendgrid",
            provider: "SendGrid",
            url: "https://app.sendgrid.com/settings/api_keys",
        },
    ),
    (
        &["twilio"],
        Guide {
            id: "twilio",
            provider: "Twilio",
            url: "https://console.twilio.com/",
        },
    ),
    (
        &["telegram"],
        Guide {
            id: "telegram",
            provider: "Telegram (BotFather)",
            url: "https://core.telegram.org/bots/features#botfather",
        },
    ),
    (
        &["discord"],
        Guide {
            id: "discord",
            provider: "Discord",
            url: "https://discord.com/developers/applications",
        },
    ),
    (
        &["heroku"],
        Guide {
            id: "heroku",
            provider: "Heroku",
            url: "https://dashboard.heroku.com/account/applications",
        },
    ),
    (
        &["shopify"],
        Guide {
            id: "shopify",
            provider: "Shopify",
            url: "https://help.shopify.com/en/manual/apps/app-types/custom-apps",
        },
    ),
];

/// Hướng dẫn cho một mã luật (khớp tiền tố tới dấu `-` hoặc hết chuỗi).
pub fn for_rule(rule: &str) -> Option<Guide> {
    GUIDES
        .iter()
        .find(|(prefixes, _)| {
            prefixes.iter().any(|p| {
                rule.strip_prefix(p)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
            })
        })
        .map(|(_, guide)| *guide)
}

/// Mọi hướng dẫn (khay đối chiếu danh sách trắng lối ra ngoài app với bảng này).
pub fn all() -> impl Iterator<Item = Guide> {
    GUIDES.iter().map(|(_, guide)| *guide)
}

/// URL của nhà cung cấp `id` - chỉ từ bảng cố định.
pub fn url_for(id: &str) -> Option<&'static str> {
    GUIDES
        .iter()
        .find(|(_, guide)| guide.id == id)
        .map(|(_, guide)| guide.url)
}

/// Dạng cảnh báo gửi lên giao diện khay (tối thiểu hoá dữ liệu): bỏ vân tay (`key`) và đường dẫn thô (`path`) - khay
/// chỉ cần `id` để ra lệnh, daemon tự tra đường dẫn - và gắn `guide` (hướng dẫn thu hồi theo mã luật, hoặc `null`).
pub fn for_ui(mut alert: serde_json::Value) -> serde_json::Value {
    let guide = alert
        .get("rule")
        .and_then(serde_json::Value::as_str)
        .and_then(for_rule);
    if let Some(object) = alert.as_object_mut() {
        object.remove("key");
        object.remove("path");
        object.insert(
            "guide".into(),
            serde_json::to_value(guide).unwrap_or(serde_json::Value::Null),
        );
    }
    alert
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_shape_drops_key_and_path_and_adds_guide() {
        let shaped = for_ui(serde_json::json!({
            "id": 7, "key": "fp", "path": "/x/config.js", "location": "config.js:1", "rule": "github-pat"
        }));
        assert!(shaped.get("key").is_none() && shaped.get("path").is_none());
        assert_eq!(shaped["id"], 7);
        assert_eq!(shaped["guide"]["id"], "github");
        let none = for_ui(serde_json::json!({ "id": 8, "location": "S8" }));
        assert!(none["guide"].is_null());
    }

    #[test]
    fn maps_rules_by_prefix_only_at_word_boundary() {
        assert_eq!(for_rule("github-pat").map(|g| g.id), Some("github"));
        assert_eq!(
            for_rule("tsuguard-aws-secret-key").map(|g| g.id),
            Some("aws")
        );
        assert_eq!(for_rule("gcp-api-key").map(|g| g.id), Some("google-cloud"));
        assert_eq!(for_rule("npmx-thing"), None);
        assert_eq!(for_rule("tsuguard-generic-password"), None);
        assert_eq!(
            url_for("github"),
            Some("https://github.com/settings/tokens")
        );
        assert_eq!(url_for("javascript:alert(1)"), None);
    }

    #[test]
    fn every_url_is_https_and_ids_unique() {
        let mut ids = std::collections::HashSet::new();
        for (_, guide) in GUIDES {
            assert!(guide.url.starts_with("https://"), "{}", guide.url);
            assert!(ids.insert(guide.id), "trùng {}", guide.id);
        }
    }
}
