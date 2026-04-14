use serde::Serialize;

// 솔직히 이 파일이 제일 노가다임. 102개 항목을 다 때려넣어야 해서...
// KISA 기준이 바뀌면 여기를 수정해야 하는데, in practice 거의 안 바뀜. (2027에 바뀔지도,,)
// 바뀌더라도 1~2개 항목 추가/수정 수준.

#[derive(Clone, Serialize)]
pub struct Control {
    pub id: &'static str,
    pub name_ko: &'static str,
    pub name_en: &'static str,
}

#[derive(Clone, Serialize)]
pub struct Category {
    pub id: &'static str,
    pub name_ko: &'static str,
    pub name_en: &'static str,
    pub controls: Vec<Control>,
}

#[derive(Clone, Serialize)]
pub struct Domain {
    pub id: u8,
    pub name_ko: &'static str,
    pub name_en: &'static str,
    pub categories: Vec<Category>,
}

// one thing to watch out for: id 포맷이 "1.1.1" 이런 식인데
// 프론트에서 이걸 DOM id로 쓰려면 점(.)을 escape 해야 함.
// 그래서 프론트에서는 data-attribute로 처리하는 게 낫다.

pub fn all_domains() -> Vec<Domain> {
    vec![
        Domain {
            id: 1,
            name_ko: "관리체계 수립 및 운영",
            name_en: "Management System Establishment and Operation",
            categories: vec![
                Category {
                    id: "1.1", name_ko: "관리체계 기반 마련", name_en: "Establishing the Management System Foundation",
                    controls: vec![
                        Control { id: "1.1.1", name_ko: "관리체계 범위 설정", name_en: "Defining ISMS-P scope" },
                        Control { id: "1.1.2", name_ko: "최고책임자 지정", name_en: "Designating chief officer" },
                        Control { id: "1.1.3", name_ko: "조직 구성", name_en: "Organizing team structure" },
                        Control { id: "1.1.4", name_ko: "범위 내 자산 식별", name_en: "Identifying assets within scope" },
                        Control { id: "1.1.5", name_ko: "이해관계자 식별 및 참여", name_en: "Identifying and engaging stakeholders" },
                    ],
                },
                Category {
                    id: "1.2", name_ko: "위험 관리", name_en: "Risk Management",
                    controls: vec![
                        Control { id: "1.2.1", name_ko: "정보자산 식별 및 분류", name_en: "Identifying and classifying information assets" },
                        Control { id: "1.2.2", name_ko: "현황 및 흐름 분석", name_en: "Analyzing current status and information flows" },
                        Control { id: "1.2.3", name_ko: "위험 평가", name_en: "Risk assessment" },
                        Control { id: "1.2.4", name_ko: "보호대책 선정", name_en: "Selecting protection measures" },
                    ],
                },
                Category {
                    id: "1.3", name_ko: "관리체계 운영", name_en: "Operating the Management System",
                    controls: vec![
                        Control { id: "1.3.1", name_ko: "보호대책 구현", name_en: "Implementing protection measures" },
                        Control { id: "1.3.2", name_ko: "보호대책 공유", name_en: "Sharing protection measures" },
                        Control { id: "1.3.3", name_ko: "운영현황 관리", name_en: "Managing operational status" },
                    ],
                },
                Category {
                    id: "1.4", name_ko: "관리체계 점검 및 개선", name_en: "Reviewing and Improving the Management System",
                    controls: vec![
                        Control { id: "1.4.1", name_ko: "법적 요구사항 준수 검토", name_en: "Reviewing compliance with legal requirements" },
                        Control { id: "1.4.2", name_ko: "관리체계 점검", name_en: "Reviewing the management system" },
                        Control { id: "1.4.3", name_ko: "관리체계 개선", name_en: "Improving the management system" },
                    ],
                },
            ],
        },
        Domain {
            id: 2,
            name_ko: "보호대책 요구사항",
            name_en: "Protection Measure Requirements",
            categories: vec![
                Category {
                    id: "2.1", name_ko: "정책, 조직, 자산 관리", name_en: "Policy, Organization, and Asset Management",
                    controls: vec![
                        Control { id: "2.1.1", name_ko: "정책의 유지관리", name_en: "Maintaining policies" },
                        Control { id: "2.1.2", name_ko: "조직의 유지관리", name_en: "Maintaining the organization" },
                        Control { id: "2.1.3", name_ko: "정보자산 관리", name_en: "Managing information assets" },
                    ],
                },
                Category {
                    id: "2.2", name_ko: "인적 보안", name_en: "Personnel Security",
                    controls: vec![
                        Control { id: "2.2.1", name_ko: "주요 직무자 지정 및 관리", name_en: "Designating key role holders" },
                        Control { id: "2.2.2", name_ko: "직무 분리", name_en: "Separation of duties" },
                        Control { id: "2.2.3", name_ko: "보안 서약", name_en: "Security pledges" },
                        Control { id: "2.2.4", name_ko: "인식제고 및 교육훈련", name_en: "Awareness and training" },
                        Control { id: "2.2.5", name_ko: "퇴직 및 직무변경 관리", name_en: "Managing resignation and role changes" },
                        Control { id: "2.2.6", name_ko: "보안 위반 시 조치", name_en: "Responding to security violations" },
                    ],
                },
                Category {
                    id: "2.3", name_ko: "외부자 보안", name_en: "Third-Party Security",
                    controls: vec![
                        Control { id: "2.3.1", name_ko: "외부자 현황 관리", name_en: "Managing third-party inventory" },
                        Control { id: "2.3.2", name_ko: "외부자 계약 시 보안", name_en: "Security in third-party contracts" },
                        Control { id: "2.3.3", name_ko: "외부자 보안 이행 관리", name_en: "Managing third-party security compliance" },
                        Control { id: "2.3.4", name_ko: "외부자 계약 변경 및 만료 시 보안", name_en: "Security on contract changes and expiry" },
                    ],
                },
                Category {
                    id: "2.4", name_ko: "물리 보안", name_en: "Physical Security",
                    controls: vec![
                        Control { id: "2.4.1", name_ko: "보호구역 지정", name_en: "Designating protected zones" },
                        Control { id: "2.4.2", name_ko: "출입통제", name_en: "Access control" },
                        Control { id: "2.4.3", name_ko: "정보시스템 보호", name_en: "Protecting information systems" },
                        Control { id: "2.4.4", name_ko: "보호설비 운영", name_en: "Operating protective facilities" },
                        Control { id: "2.4.5", name_ko: "보호구역 내 작업", name_en: "Work within protected zones" },
                        Control { id: "2.4.6", name_ko: "반출입 기기 통제", name_en: "Controlling devices brought in/out" },
                        Control { id: "2.4.7", name_ko: "업무환경 보안", name_en: "Work environment security" },
                    ],
                },
                Category {
                    id: "2.5", name_ko: "인증 및 권한 관리", name_en: "Authentication and Authorization Management",
                    controls: vec![
                        Control { id: "2.5.1", name_ko: "사용자 계정 관리", name_en: "Managing user accounts" },
                        Control { id: "2.5.2", name_ko: "사용자 식별", name_en: "User identification" },
                        Control { id: "2.5.3", name_ko: "사용자 인증", name_en: "User authentication" },
                        Control { id: "2.5.4", name_ko: "비밀번호 관리", name_en: "Password management" },
                        Control { id: "2.5.5", name_ko: "특수 계정 및 권한 관리", name_en: "Managing privileged accounts" },
                        Control { id: "2.5.6", name_ko: "접근권한 검토", name_en: "Reviewing access rights" },
                    ],
                },
                Category {
                    id: "2.6", name_ko: "접근통제", name_en: "Access Control",
                    controls: vec![
                        Control { id: "2.6.1", name_ko: "네트워크 접근", name_en: "Network access" },
                        Control { id: "2.6.2", name_ko: "정보시스템 접근", name_en: "Information system access" },
                        Control { id: "2.6.3", name_ko: "응용프로그램 접근", name_en: "Application access" },
                        Control { id: "2.6.4", name_ko: "데이터베이스 접근", name_en: "Database access" },
                        Control { id: "2.6.5", name_ko: "무선 네트워크 접근", name_en: "Wireless network access" },
                        Control { id: "2.6.6", name_ko: "원격 접근 통제", name_en: "Remote access control" },
                        Control { id: "2.6.7", name_ko: "인터넷 접속 통제", name_en: "Internet access control" },
                    ],
                },
                Category {
                    id: "2.7", name_ko: "암호화 적용", name_en: "Cryptography",
                    controls: vec![
                        Control { id: "2.7.1", name_ko: "암호정책 적용", name_en: "Applying cryptographic policy" },
                        Control { id: "2.7.2", name_ko: "암호키 관리", name_en: "Cryptographic key management" },
                    ],
                },
                Category {
                    id: "2.8", name_ko: "정보시스템 도입 및 개발 보안", name_en: "Information System Acquisition and Development Security",
                    controls: vec![
                        Control { id: "2.8.1", name_ko: "보안 요구사항 정의", name_en: "Defining security requirements" },
                        Control { id: "2.8.2", name_ko: "보안 요구사항 검토 및 시험", name_en: "Reviewing and testing security requirements" },
                        Control { id: "2.8.3", name_ko: "시험과 운영 환경 분리", name_en: "Separating test and production environments" },
                        Control { id: "2.8.4", name_ko: "시험 데이터 보안", name_en: "Test data security" },
                        Control { id: "2.8.5", name_ko: "소스 프로그램 관리", name_en: "Managing source code" },
                        Control { id: "2.8.6", name_ko: "운영환경 이관", name_en: "Releasing to production environment" },
                    ],
                },
                Category {
                    id: "2.9", name_ko: "시스템 및 서비스 운영 관리", name_en: "System and Service Operations Management",
                    controls: vec![
                        Control { id: "2.9.1", name_ko: "변경관리", name_en: "Change management" },
                        Control { id: "2.9.2", name_ko: "성능 및 장애관리", name_en: "Performance and incident management" },
                        Control { id: "2.9.3", name_ko: "백업 및 복구 관리", name_en: "Backup and recovery management" },
                        Control { id: "2.9.4", name_ko: "로그 및 접속기록 관리", name_en: "Log and access record management" },
                        Control { id: "2.9.5", name_ko: "로그 및 접속기록 점검", name_en: "Log and access record review" },
                        Control { id: "2.9.6", name_ko: "시간 동기화", name_en: "Time synchronization" },
                        Control { id: "2.9.7", name_ko: "정보자산의 재사용 및 폐기", name_en: "Reuse and disposal of information assets" },
                    ],
                },
                Category {
                    id: "2.10", name_ko: "시스템 및 서비스 보안 관리", name_en: "System and Service Security Management",
                    controls: vec![
                        Control { id: "2.10.1", name_ko: "보안시스템 운영", name_en: "Operating security systems" },
                        Control { id: "2.10.2", name_ko: "클라우드 보안", name_en: "Cloud security" },
                        Control { id: "2.10.3", name_ko: "공개서버 보안", name_en: "Public server security" },
                        Control { id: "2.10.4", name_ko: "전자거래 및 핀테크 보안", name_en: "E-commerce and fintech security" },
                        Control { id: "2.10.5", name_ko: "정보전송 보안", name_en: "Information transmission security" },
                        Control { id: "2.10.6", name_ko: "업무용 단말기기 보안", name_en: "Business endpoint security" },
                        Control { id: "2.10.7", name_ko: "보조저장매체 관리", name_en: "Removable storage media management" },
                        Control { id: "2.10.8", name_ko: "패치관리", name_en: "Patch management" },
                        Control { id: "2.10.9", name_ko: "악성코드 통제", name_en: "Malware control" },
                    ],
                },
                Category {
                    id: "2.11", name_ko: "사고 예방 및 대응", name_en: "Incident Prevention and Response",
                    controls: vec![
                        Control { id: "2.11.1", name_ko: "사고 예방 및 대응체계 구축", name_en: "Establishing incident response framework" },
                        Control { id: "2.11.2", name_ko: "취약점 점검 및 조치", name_en: "Vulnerability inspection and remediation" },
                        Control { id: "2.11.3", name_ko: "이상행위 분석 및 모니터링", name_en: "Anomaly analysis and monitoring" },
                        Control { id: "2.11.4", name_ko: "사고 대응 훈련 및 개선", name_en: "Incident response drills and improvement" },
                        Control { id: "2.11.5", name_ko: "사고 대응 및 복구", name_en: "Incident response and recovery" },
                    ],
                },
                Category {
                    id: "2.12", name_ko: "재해복구", name_en: "Disaster Recovery",
                    controls: vec![
                        Control { id: "2.12.1", name_ko: "재해, 재난 대비 안전조치", name_en: "Safety measures for disasters" },
                        Control { id: "2.12.2", name_ko: "재해복구 시험 및 개선", name_en: "Disaster recovery testing and improvement" },
                    ],
                },
            ],
        },
        Domain {
            id: 3,
            name_ko: "개인정보 처리 단계별 요구사항",
            name_en: "Personal Information Processing Stage Requirements",
            categories: vec![
                Category {
                    id: "3.1", name_ko: "개인정보 수집 시 보호조치", name_en: "Protection Measures When Collecting Personal Information",
                    controls: vec![
                        Control { id: "3.1.1", name_ko: "개인정보 수집 제한", name_en: "Restricting personal information collection" },
                        Control { id: "3.1.2", name_ko: "개인정보의 수집 동의", name_en: "Consent for collection" },
                        Control { id: "3.1.3", name_ko: "주민등록번호 처리 제한", name_en: "Restricting resident registration number processing" },
                        Control { id: "3.1.4", name_ko: "민감정보 및 고유식별정보의 처리 제한", name_en: "Restricting sensitive/unique ID info processing" },
                        Control { id: "3.1.5", name_ko: "간접수집 보호조치", name_en: "Protection for indirect collection" },
                        Control { id: "3.1.6", name_ko: "영상정보처리기기 설치·운영", name_en: "Video surveillance device operation" },
                        Control { id: "3.1.7", name_ko: "홍보 및 마케팅 목적 활용 시 조치", name_en: "Measures for marketing use" },
                    ],
                },
                Category {
                    id: "3.2", name_ko: "개인정보 보유 및 이용 시 보호조치", name_en: "Protection When Retaining and Using Personal Information",
                    controls: vec![
                        Control { id: "3.2.1", name_ko: "개인정보 현황 관리", name_en: "Managing personal information inventory" },
                        Control { id: "3.2.2", name_ko: "개인정보 품질 관리", name_en: "Personal information quality management" },
                        Control { id: "3.2.3", name_ko: "개인정보 표시제한 및 이용 시 보호조치", name_en: "Masking and protection during use" },
                        Control { id: "3.2.4", name_ko: "이용자 단말기 접근 보호", name_en: "Protecting user device access" },
                        Control { id: "3.2.5", name_ko: "개인정보 목적 외 이용 및 제공", name_en: "Use beyond original purpose" },
                    ],
                },
                Category {
                    id: "3.3", name_ko: "개인정보 제공 시 보호조치", name_en: "Protection When Providing Personal Information",
                    controls: vec![
                        Control { id: "3.3.1", name_ko: "개인정보 제3자 제공", name_en: "Providing to third parties" },
                        Control { id: "3.3.2", name_ko: "개인정보 처리업무 위탁", name_en: "Outsourcing processing tasks" },
                        Control { id: "3.3.3", name_ko: "영업의 양수 등에 따른 개인정보 이전", name_en: "Transfer due to business succession" },
                        Control { id: "3.3.4", name_ko: "개인정보의 국외 이전", name_en: "Cross-border transfer" },
                    ],
                },
                Category {
                    id: "3.4", name_ko: "개인정보 파기 시 보호조치", name_en: "Protection When Destroying Personal Information",
                    controls: vec![
                        Control { id: "3.4.1", name_ko: "개인정보의 파기", name_en: "Destruction of personal information" },
                        Control { id: "3.4.2", name_ko: "처리목적 달성 후 보유 시 조치", name_en: "Measures for retention after purpose fulfilled" },
                    ],
                },
                Category {
                    id: "3.5", name_ko: "정보주체 권리보호", name_en: "Protecting Data Subject Rights",
                    controls: vec![
                        Control { id: "3.5.1", name_ko: "개인정보처리방침 공개", name_en: "Publishing privacy policy" },
                        Control { id: "3.5.2", name_ko: "정보주체 권리보장", name_en: "Guaranteeing data subject rights" },
                        Control { id: "3.5.3", name_ko: "이동형 영상정보처리기기 운영", name_en: "Operating mobile video surveillance" },
                        Control { id: "3.5.4", name_ko: "가명정보 처리", name_en: "Processing pseudonymized information" },
                    ],
                },
            ],
        },
    ]
}
