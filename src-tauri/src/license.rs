use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LicenseWarning {
    pub severity: String, // "high" | "medium" | "info"
    pub title: String,
    pub detail: String,
    pub repos: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum LicenseCategory {
    Permissive, // MIT, Apache-2.0, BSD, ISC, Unlicense, 0BSD, CC0, public domain (SQLite blessing)
    WeakCopyleft, // LGPL, MPL-2.0, EPL
    StrongCopyleft, // GPL-2.0, GPL-3.0
    NetworkCopyleft, // AGPL-3.0
    MissingOrUnknown,
}

fn classify(spdx: &str) -> LicenseCategory {
    let s = spdx.trim().to_uppercase();
    if s.is_empty() || s == "NOASSERTION" || s == "NONE" || s == "UNKNOWN" {
        return LicenseCategory::MissingOrUnknown;
    }
    if s.contains("AGPL") {
        return LicenseCategory::NetworkCopyleft;
    }
    if s.contains("LGPL") || s.contains("MPL") || s.contains("EPL") {
        return LicenseCategory::WeakCopyleft;
    }
    if s.contains("GPL") {
        return LicenseCategory::StrongCopyleft;
    }
    if s.contains("MIT")
        || s.contains("APACHE")
        || s.contains("BSD")
        || s.contains("ISC")
        || s.contains("UNLICENSE")
        || s.contains("CC0")
        || s.contains("ZLIB")
        || s.contains("BLESSING")
        || s.contains("PUBLIC-DOMAIN")
        || s.contains("WTFPL")
        || s == "PSF-2.0"
        || s == "BSL-1.0"
    {
        return LicenseCategory::Permissive;
    }
    LicenseCategory::MissingOrUnknown
}

pub fn analyze_licenses(repo_licenses: &[(String, String)]) -> Vec<LicenseWarning> {
    let mut warnings = Vec::new();
    let mut agpl = Vec::new();
    let mut gpl = Vec::new();
    let mut weak = Vec::new();
    let mut missing = Vec::new();
    let mut gpl2_only = Vec::new();
    let mut apache2 = Vec::new();

    for (repo, lic) in repo_licenses {
        let up = lic.trim().to_uppercase();
        if up == "GPL-2.0-ONLY" || up == "GPL-2.0" {
            gpl2_only.push(repo.clone());
        }
        if up.contains("APACHE-2.0") {
            apache2.push(repo.clone());
        }
        match classify(lic) {
            LicenseCategory::NetworkCopyleft => agpl.push(format!("{} ({})", repo, lic)),
            LicenseCategory::StrongCopyleft => gpl.push(format!("{} ({})", repo, lic)),
            LicenseCategory::WeakCopyleft => weak.push(format!("{} ({})", repo, lic)),
            LicenseCategory::MissingOrUnknown => missing.push(repo.clone()),
            LicenseCategory::Permissive => {}
        }
    }

    if !agpl.is_empty() {
        warnings.push(LicenseWarning {
            severity: "high".to_string(),
            title: tl!("AGPL (Ağ Copyleft) Uyarısı", "AGPL (Network Copyleft) Warning"),
            detail: tl!("AGPL lisanslı kodu SaaS veya ağ üzerinden sunarsanız tüm birleşik ürünün kaynak kodunu açmanız gerekir. Kapalı kaynak ticari ürün için doğrudan kod birleştirme önerilmez; yalnızca ilham/temiz oda (clean-room) tasarım yapın.", "If you serve AGPL code as SaaS or over a network, you must publish the source of the whole combined product. Merging code directly is not advised for a closed-source commercial product; use it only for inspiration or a clean-room design."),
            repos: agpl,
        });
    }

    if !gpl2_only.is_empty() && !apache2.is_empty() {
        let mut combined = gpl2_only.clone();
        combined.extend(apache2.clone());
        warnings.push(LicenseWarning {
            severity: "high".to_string(),
            title: tl!("GPL-2.0 ve Apache-2.0 Uyumsuzluğu", "GPL-2.0 and Apache-2.0 Incompatibility"),
            detail: tl!("GPL-2.0-only ile Apache-2.0 doğrudan aynı ikili içinde birleştirilemez. Ya ayrı servis/süreç olarak ayırın ya da alternatif kütüphane seçin.", "GPL-2.0-only and Apache-2.0 cannot be combined in the same binary. Split them into separate services/processes or pick an alternative library."),
            repos: combined,
        });
    }

    if !gpl.is_empty() {
        warnings.push(LicenseWarning {
            severity: "medium".to_string(),
            title: tl!("Güçlü Copyleft (GPL) Uyarısı", "Strong Copyleft (GPL) Warning"),
            detail: tl!("GPL lisanslı bileşenleri doğrudan koda dahil ederseniz yeni ürün de GPL ile dağıtılmak zorundadır. Ticari/kapalı kaynak düşünüyorsanız bu özelliği sıfırdan yazın.", "If you include GPL components directly, the new product must also be distributed under the GPL. For a commercial/closed-source product, write this feature from scratch."),
            repos: gpl,
        });
    }

    if !weak.is_empty() {
        warnings.push(LicenseWarning {
            severity: "info".to_string(),
            title: tl!("Zayıf Copyleft (LGPL/MPL) Notu", "Weak Copyleft (LGPL/MPL) Note"),
            detail: tl!("Bu kütüphanelerde yapılan değişiklikler açık kalmalıdır; ancak dinamik bağlama veya ayrı dosya sınırında ana ürün farklı lisans kullanabilir.", "Changes to these libraries must stay open, but with dynamic linking or a separate file boundary the main product can use a different license."),
            repos: weak,
        });
    }

    if !missing.is_empty() {
        warnings.push(LicenseWarning {
            severity: "medium".to_string(),
            title: tl!("Lisans Bulunamadı / Belirsiz", "License Missing / Unclear"),
            detail: tl!("Lisansı olmayan veya tanınmayan repolar varsayılan olarak tüm hakları saklı (All Rights Reserved) kabul edilir. Lisans dosyasını elle kontrol edin; doğrulanana kadar kodu kopyalamayın, yalnızca mimari fikir için inceleyin.", "Repos with no or an unrecognized license are All Rights Reserved by default. Check the license file manually; until confirmed, do not copy code, only study it for architecture ideas."),
            repos: missing,
        });
    }

    if warnings.is_empty() && !repo_licenses.is_empty() {
        warnings.push(LicenseWarning {
            severity: "info".to_string(),
            title: tl!("Lisanslar Uyumlu (Permissive)", "Licenses Compatible (Permissive)"),
            detail: tl!("Seçilen repolar MIT/Apache/BSD gibi izin verici lisanslara sahip. Telif bildirimlerini (NOTICE/LICENSE) koruyarak ticari veya açık kaynak ürün geliştirebilirsiniz.", "The selected repos use permissive licenses such as MIT/Apache/BSD. Keep the copyright notices (NOTICE/LICENSE) and you can build a commercial or open-source product."),
            repos: repo_licenses.iter().map(|(r, l)| format!("{} ({})", r, l)).collect(),
        });
    }

    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_permissive_ok() {
        let res = analyze_licenses(&[
            ("a/b".into(), "MIT".into()),
            ("c/d".into(), "Apache-2.0".into()),
        ]);
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].severity, "info");
    }

    #[test]
    fn test_agpl_high_warning() {
        let res = analyze_licenses(&[
            ("a/b".into(), "MIT".into()),
            ("c/d".into(), "AGPL-3.0".into()),
        ]);
        assert!(res
            .iter()
            .any(|w| w.severity == "high" && w.title.contains("AGPL")));
    }

    #[test]
    fn test_gpl2_apache2_conflict() {
        let res = analyze_licenses(&[
            ("a/b".into(), "GPL-2.0".into()),
            ("c/d".into(), "Apache-2.0".into()),
        ]);
        assert!(res
            .iter()
            .any(|w| w.severity == "high" && w.title.contains("Uyumsuzluğu")));
    }

    #[test]
    fn test_public_domain_and_unknown() {
        let res = analyze_licenses(&[("sqlite/sqlite".into(), "blessing".into())]);
        assert_eq!(res[0].severity, "info");
        let res = analyze_licenses(&[("a/b".into(), "NOASSERTION".into())]);
        assert_eq!(res[0].severity, "medium");
        let res = analyze_licenses(&[("a/b".into(), "LGPL-3.0".into())]);
        assert!(res.iter().any(|w| w.title.contains("Zayıf")));
    }
}
