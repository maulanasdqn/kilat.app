use dioxus::prelude::*;

use crate::parts::build_part;
use crate::parts::Part;
use crate::parts::ShowPart;
use crate::route::Route;
use crate::views::customers::ShowCustomers;
use crate::views::customers::ShowMetrics;
use crate::views::ShowCollect;
use crate::views::ShowJobDetail;
use crate::views::ShowJobs;
use crate::views::ShowPlayground;
use crate::views::ShowTenants;

build_part! {
    show_staff, Part::Staff;
    Collect {} => ShowCollect;
    Playground {} => ShowPlayground;
    Jobs {} => ShowJobs;
    JobDetail { id: String } => ShowJobDetail;
    Tenants {} => ShowTenants;
    Metrics {} => ShowMetrics;
    Customers { month: String } => ShowCustomers;
}
