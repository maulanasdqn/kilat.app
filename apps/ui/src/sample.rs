use crate::ui::chart::BarPoint;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum JobStatus {
    Completed,
    Running,
    Failed,
    Pending,
}

impl JobStatus {
    pub fn as_label(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Running => "running",
            Self::Failed => "failed",
            Self::Pending => "pending",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct JobSample {
    pub id: &'static str,
    pub url: &'static str,
    pub status: JobStatus,
    pub tenant: &'static str,
    pub created_at: &'static str,
    pub duration_millis: u32,
}

const fn build_job(
    id: &'static str,
    url: &'static str,
    status: JobStatus,
    created_at: &'static str,
) -> JobSample {
    JobSample {
        id,
        url,
        status,
        tenant: "acme-store",
        created_at,
        duration_millis: 1240,
    }
}

pub fn list_jobs() -> Vec<JobSample> {
    vec![
        build_job(
            "job-7f3a",
            "https://shop.example.com/kaos-polos",
            JobStatus::Completed,
            "2 min ago",
        ),
        build_job(
            "job-7f39",
            "https://shop.example.com/hoodie-oversize",
            JobStatus::Running,
            "3 min ago",
        ),
        build_job(
            "job-7f38",
            "https://news.example.org/trend-2027",
            JobStatus::Completed,
            "8 min ago",
        ),
        build_job(
            "job-7f37",
            "https://market.example.id/sepatu-lari",
            JobStatus::Failed,
            "12 min ago",
        ),
        build_job(
            "job-7f36",
            "https://shop.example.com/tas-kanvas",
            JobStatus::Pending,
            "15 min ago",
        ),
        build_job(
            "job-7f35",
            "https://blog.example.dev/ads-hook",
            JobStatus::Completed,
            "21 min ago",
        ),
        build_job(
            "job-7f34",
            "https://market.example.id/skincare-set",
            JobStatus::Completed,
            "34 min ago",
        ),
        build_job(
            "job-7f33",
            "https://shop.example.com/jaket-denim",
            JobStatus::Failed,
            "1 h ago",
        ),
    ]
}

pub fn find_job(id: &str) -> Option<JobSample> {
    list_jobs().into_iter().find(|job| job.id == id)
}

#[derive(Clone, PartialEq)]
pub struct TenantSample {
    pub name: &'static str,
    pub email: &'static str,
    pub plan: &'static str,
    pub api_key: &'static str,
    pub is_active: bool,
    pub request_count: u32,
}

pub fn list_tenants() -> Vec<TenantSample> {
    vec![
        TenantSample {
            name: "Acme Store",
            email: "ops@acme.example",
            plan: "pro",
            api_key: "sk_live_8f2c91d04ab7",
            is_active: true,
            request_count: 18_420,
        },
        TenantSample {
            name: "Batik Nusantara",
            email: "team@batik.example",
            plan: "starter",
            api_key: "sk_live_3d71aa90c2fe",
            is_active: true,
            request_count: 6_115,
        },
        TenantSample {
            name: "Kopi Senja",
            email: "hello@kopi.example",
            plan: "free",
            api_key: "sk_live_b40e6c18f7d3",
            is_active: false,
            request_count: 412,
        },
    ]
}

#[derive(Clone, PartialEq)]
pub struct CarrierSample {
    pub name: &'static str,
    pub region: &'static str,
    pub proxy_url: &'static str,
    pub is_active: bool,
    pub success_percent: u32,
    pub latency_millis: u32,
}

pub fn list_carriers() -> Vec<CarrierSample> {
    vec![
        CarrierSample {
            name: "Jakarta Mobile",
            region: "ID",
            proxy_url: "socks5://jkt-1.example:1080",
            is_active: true,
            success_percent: 98,
            latency_millis: 240,
        },
        CarrierSample {
            name: "Singapore DC",
            region: "SG",
            proxy_url: "socks5://sg-2.example:1080",
            is_active: true,
            success_percent: 95,
            latency_millis: 120,
        },
        CarrierSample {
            name: "Surabaya Mobile",
            region: "ID",
            proxy_url: "socks5://sby-1.example:1080",
            is_active: false,
            success_percent: 81,
            latency_millis: 410,
        },
    ]
}

pub fn list_hourly_jobs() -> Vec<BarPoint> {
    let counts = [
        42, 38, 30, 24, 20, 26, 48, 72, 96, 120, 134, 128, 118, 140, 152, 146, 138, 126, 110, 98,
        86, 74, 60, 50,
    ];
    counts
        .iter()
        .enumerate()
        .map(|(hour, value)| BarPoint {
            label: format!("{hour:02}:00"),
            value: *value,
        })
        .collect()
}
