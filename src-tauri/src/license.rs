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
            title: "AGPL (Ağ Copyleft) Uyarısı".to_string(),
            detail: "AGPL lisanslı kodu SaaS veya ağ üzerinden sunarsanız tüm birleşik ürünün kaynak kodunu açmanız gerekir. Kapalı kaynak ticari ürün için doğrudan kod birleştirme önerilmez; yalnızca ilham/temiz oda (clean-room) tasarım yapın.".to_string(),
            repos: agpl,
        });
    }

    if !gpl2_only.is_empty() && !apache2.is_empty() {
        let mut combined = gpl2_only.clone();
        combined.extend(apache2.clone());
        warnings.push(LicenseWarning {
            severity: "high".to_string(),
            title: "GPL-2.0 ve Apache-2.0 Uyumsuzluğu".to_string(),
            detail: "GPL-2.0-only ile Apache-2.0 doğrudan aynı ikili içinde birleştirilemez. Ya ayrı servis/süreç olarak ayırın ya da alternatif kütüphane seçin.".to_string(),
            repos: combined,
        });
    }

    if !gpl.is_empty() {
        warnings.push(LicenseWarning {
            severity: "medium".to_string(),
            title: "Güçlü Copyleft (GPL) Uyarısı".to_string(),
            detail: "GPL lisanslı bileşenleri doğrudan koda dahil ederseniz yeni ürün de GPL ile dağıtılmak zorundadır. Ticari/kapalı kaynak düşünüyorsanız bu özelliği sıfırdan yazın.".to_string(),
            repos: gpl,
        });
    }

    if !weak.is_empty() {
        warnings.push(LicenseWarning {
            severity: "info".to_string(),
            title: "Zayıf Copyleft (LGPL/MPL) Notu".to_string(),
            detail: "Bu kütüphanelerde yapılan değişiklikler açık kalmalıdır; ancak dinamik bağlama veya ayrı dosya sınırında ana ürün farklı lisans kullanabilir.".to_string(),
            repos: weak,
        });
    }

    if !missing.is_empty() {
        warnings.push(LicenseWarning {
            severity: "medium".to_string(),
            title: "Lisans Bulunamadı / Belirsiz".to_string(),
            detail: "Lisansı olmayan veya tanınmayan repolar varsayılan olarak tüm hakları saklı (All Rights Reserved) kabul edilir. Lisans dosyasını elle kontrol edin; doğrulanana kadar kodu kopyalamayın, yalnızca mimari fikir için inceleyin.".to_string(),
            repos: missing,
        });
    }

    if warnings.is_empty() && !repo_licenses.is_empty() {
        warnings.push(LicenseWarning {
            severity: "info".to_string(),
            title: "Lisanslar Uyumlu (Permissive)".to_string(),
            detail: "Seçilen repolar MIT/Apache/BSD gibi izin verici lisanslara sahip. Telif bildirimlerini (NOTICE/LICENSE) koruyarak ticari veya açık kaynak ürün geliştirebilirsiniz.".to_string(),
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
