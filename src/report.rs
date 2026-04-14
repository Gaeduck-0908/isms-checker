use crate::controls::all_domains;
use crate::models::{CheckRequest, Status};
use chrono::Local;

// what usually happens is 사람들이 보고서를 "예쁘게" 만들려고 하는데
// in practice 마크다운이면 충분함. 어차피 이걸 받아서 confluence나 notion에 붙여넣기 하거든.
// PDF 변환은 pandoc 같은 외부 도구한테 맡기는 게 맞음.

pub fn generate_markdown(req: &CheckRequest) -> String {
    let domains = all_domains();
    let now = Local::now().format("%Y-%m-%d %H:%M");

    let mut pass = 0u32;
    let mut fail = 0u32;
    let mut na = 0u32;

    for r in &req.results {
        match r.status {
            Status::Compliant => pass += 1,
            Status::NonCompliant => fail += 1,
            Status::Na => na += 1,
        }
    }

    let total = pass + fail + na;
    let rate = if pass + fail > 0 {
        pass as f64 / (pass + fail) as f64 * 100.0
    } else {
        0.0
    };

    let mut md = format!(
        "# ISMS-P 인증기준 점검 결과\n\n\
         - **조직**: {}\n\
         - **인증범위**: {}\n\
         - **점검일시**: {}\n\n---\n\n\
         ## 점검 결과 요약\n\n\
         | 항목 | 건수 | 비율 |\n|------|------|------|\n\
         | 준수 | {} | {:.1}% |\n\
         | 비준수 | {} | {:.1}% |\n\
         | 해당없음 | {} | - |\n\
         | **합계** | **{}** | |\n\n",
        req.org_name,
        req.scope.as_deref().unwrap_or("미지정"),
        now,
        pass, rate,
        fail, 100.0 - rate,
        na,
        total,
    );

    // 상세 테이블
    md.push_str("## 통제항목별 상태\n\n| ID | 항목 | 상태 |\n|-----|------|------|\n");

    for domain in &domains {
        for cat in &domain.categories {
            for ctrl in &cat.controls {
                let status_str = req.results.iter()
                    .find(|r| r.id == ctrl.id)
                    .map(|r| match r.status {
                        Status::Compliant => "✓ 준수",
                        Status::NonCompliant => "✗ 비준수",
                        Status::Na => "- 해당없음",
                    })
                    .unwrap_or("- 미점검");
                md.push_str(&format!("| {} | {} | {} |\n", ctrl.id, ctrl.name_ko, status_str));
            }
        }
    }

    // 갭 분석 — 비준수 항목만 뽑아서 도메인별로 그룹핑
    let fail_items: Vec<_> = req.results.iter()
        .filter(|r| r.status == Status::NonCompliant)
        .collect();

    md.push_str("\n## 갭 분석 및 개선 권고\n\n");

    if fail_items.is_empty() {
        md.push_str("비준수 항목 없음 — 모든 해당 통제항목이 준수 상태입니다.\n");
    } else {
        for domain in &domains {
            let mut domain_fails = Vec::new();
            for cat in &domain.categories {
                for ctrl in &cat.controls {
                    if fail_items.iter().any(|r| r.id == ctrl.id) {
                        domain_fails.push((ctrl.id, ctrl.name_ko, &cat.name_ko));
                    }
                }
            }
            if !domain_fails.is_empty() {
                md.push_str(&format!("### {} ({})\n\n비준수 {}건:\n\n",
                    domain.name_ko, domain.name_en, domain_fails.len()));
                for (id, name, cat) in &domain_fails {
                    md.push_str(&format!("- **{}** {} ({})\n", id, name, cat));
                }
                md.push_str("\n");
            }
        }

        md.push_str("### 우선순위별 조치 권고\n\n\
            **즉시 조치 (HIGH)**: 개인정보 수집·처리 관련 비준수, 접근통제 미비\n\n\
            **단기 조치 (MEDIUM)**: 인적 보안, 물리 보안, 암호화 관련 비준수\n\n\
            **중장기 계획 (LOW)**: 관리체계 문서화, 교육 프로그램, 재해복구 계획\n\n");
    }

    md.push_str(&format!("\n---\n\n참고: [KISA ISMS-P 인증](https://isms.kisa.or.kr)\n"));
    md
}
