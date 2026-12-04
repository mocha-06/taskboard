use laravel::db::seeder;
use laravel::model::create;
use laravel::time::{Dates, ToSpan};

use crate::models::{Priority, Status, Task};

#[seeder]
pub async fn demo() -> laravel::Result<()> {
    if Task::query().count().await? > 0 {
        return Ok(());
    }

    let today = laravel::now().in_tz("Asia/Tokyo")?.date();
    let examples = [
        (
            "紹介文の下書き",
            "制作背景と技術選定を短くまとめる。",
            Status::Todo,
            Priority::Medium,
            Some(today.plus(5.days())),
        ),
        (
            "スマートフォンでの動作確認",
            "入力フォームとボードを狭い画面で試す。",
            Status::Todo,
            Priority::Low,
            None,
        ),
        (
            "公開用スクリーンショット",
            "ボード全体と編集フォームを撮影する。",
            Status::Todo,
            Priority::High,
            Some(today.plus(2.days())),
        ),
        (
            "入力エラーの表示を確認",
            "空のタスク名と無効な期限を試す。",
            Status::Doing,
            Priority::High,
            Some(today.minus(1.days())),
        ),
        (
            "README を整える",
            "起動コマンドとデモの手順を追加する。",
            Status::Doing,
            Priority::Medium,
            Some(today.plus(1.days())),
        ),
        (
            "タスクのデータモデル",
            "状態・優先度・期限の列を定義する。",
            Status::Done,
            Priority::Medium,
            None,
        ),
        (
            "ボードのレイアウト",
            "未着手・進行中・完了の3列を作成する。",
            Status::Done,
            Priority::Low,
            Some(today.minus(3.days())),
        ),
        (
            "タスク追加フォーム",
            "保存後にボードを更新する。",
            Status::Done,
            Priority::High,
            Some(today.minus(2.days())),
        ),
    ];

    for (title, description, status, priority, due_on) in examples {
        create!(Task {
            title,
            description: Some(description.to_owned()),
            status,
            priority,
            due_on,
        })
        .await?;
    }

    Ok(())
}
