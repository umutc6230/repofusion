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
    Permissive,      // MIT, Apache-2.0, BSD, ISC, Unlicense, 0BSD, CC0
    WeakCopyleft,    // LGPL, MPL-2.0, EPL
    StrongCopyleft,  // GPL-2.0, GPL-3.0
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
            title: "AGPL (Ag Copyleft) Uyarisi".to_string(),
            detail: "AGPL lisansli kodu SaaS veya ag uzerinden sunarsaniz tum birlesik urunun kaynak kodunu acmaniz gerekir. Kapali kaynak ticari urun icin dogrudan kod birlestirme onerilmez; sadece ilham/temiz oda (clean-room) tasarim yapin.".to_string(),
            repos: agpl,
        });
    }

    if !gpl2_only.is_empty() && !apache2.is_empty() {
        let mut combined = gpl2_only.clone();
        combined.extend(apache2.clone());
        warnings.push(LicenseWarning {
            severity: "high".to_string(),
            title: "GPL-2.0 ve Apache-2.0 Uyumsuzlugu".to_string(),
            detail: "GPL-2.0-only ile Apache-2.0 dogrudan ayni ikili icinde birlestirilemez. Ya ayri servis/surec olarak ayirin ya da alternatif kutuphane secin.".to_string(),
            repos: combined,
        });
    }

    if !gpl.is_empty() {
        warnings.push(LicenseWarning {
            severity: "medium".to_string(),
            title: "Guclu Copyleft (GPL) Uyarisi".to_string(),
            detail: "GPL lisansli bilesenleri dogrudan koda dahil ederseniz yeni urun de GPL ile dagitilmak zorundadir. Ticari/kapali kaynak dusunuyorsaniz bu ozelligi sifirdan yazin.".to_string(),
            repos: gpl,
        });
    }

    if !weak.is_empty() {
        warnings.push(LicenseWarning {
            severity: "info".to_string(),
            title: "Zayif Copyleft (LGPL/MPL) Notu".to_string(),
            detail: "Bu kutuphanelerde yapilan degisiklikler acik kalmalidir; ancak dinamik baglama veya ayri dosya sinirinda ana urun farkli lisans kullanabilir.".to_string(),
            repos: weak,
        });
    }

    if !missing.is_empty() {
        warnings.push(LicenseWarning {
            severity: "medium".to_string(),
            title: "Lisans Bulunamadi / Belirsiz".to_string(),
            detail: "Lisansi olmayan repolar varsayilan olarak tum haklari sakli (All Rights Reserved) kabul edilir. Kodu kopyalamayin, yalnizca mimari fikir icin inceleyin.".to_string(),
            repos: missing,
        });
    }

    if warnings.is_empty() && !repo_licenses.is_empty() {
        warnings.push(LicenseWarning {
            severity: "info".to_string(),
            title: "Lisanslar Uyumlu (Permissive)".to_string(),
            detail: "Secilen repolar MIT/Apache/BSD gibi izin verici lisanslara sahip. Telif bildirimlerini (NOTICE/LICENSE) koruyarak ticari veya acik kaynak urun gelistirebilirsiniz.".to_string(),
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
        assert!(res.iter().any(|w| w.severity == "high" && w.title.contains("AGPL")));
    }

    #[test]
    fn test_gpl2_apache2_conflict() {
        let res = analyze_licenses(&[
            ("a/b".into(), "GPL-2.0".into()),
            ("c/d".into(), "Apache-2.0".into()),
        ]);
        assert!(res.iter().any(|w| w.severity == "high" && w.title.contains("Uyumsuzlugu")));
    }
}
