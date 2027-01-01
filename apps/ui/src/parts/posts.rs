use dioxus::prelude::*;

use crate::parts::build_part;
use crate::parts::Part;
use crate::parts::ShowPart;
use crate::route::Route;
use crate::views::create::answer_post::ShowAnswerPost;
use crate::views::create::own_post::ShowOwnPost;
use crate::views::list_query::ListQuery;
use crate::views::ShowAgainCheck;
use crate::views::ShowAskedIdea;
use crate::views::ShowCreate;
use crate::views::ShowLikePost;
use crate::views::ShowMakeVersion;
use crate::views::ShowOneResult;
use crate::views::ShowPostList;
use crate::views::ShowPostPage;
use crate::views::ShowResults;
use crate::views::ShowStartPost;
use crate::views::ShowVideoFile;
use crate::views::ShowVideoPage;

build_part! {
    show_posts, Part::Posts;
    Create {} => ShowCreate;
    AskedIdea {} => ShowAskedIdea;
    MakeVersion { id: String } => ShowMakeVersion;
    LikePost { id: String } => ShowLikePost;
    AnswerPost { id: String, kind: String } => ShowAnswerPost;
    StartPost { opening: String } => ShowStartPost;
    OwnPost { id: String } => ShowOwnPost;
    PostList { list: ListQuery } => ShowPostList;
    PostPage { id: String } => ShowPostPage;
    AgainCheck { id: String } => ShowAgainCheck;
    VideoPage { id: String } => ShowVideoPage;
    VideoFilePage { id: String } => ShowVideoFile;
    Results { list: ListQuery } => ShowResults;
    OneResult { id: String, turn: String } => ShowOneResult;
}
