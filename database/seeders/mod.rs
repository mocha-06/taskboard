use laravel::db;
use laravel::model::create;
use laravel::time::{Dates, ToSpan};

use crate::models::{Priority, Status, Tag, Task};

pub async fn seed_board(user_id: u64) -> laravel::Result<()> {
    let today = Task::board_date()?;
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

    db::transaction(async |_| {
        let planning = create!(Tag {
            user_id: Some(user_id),
            name: "準備"
        })
        .await?;
        let development = create!(Tag {
            user_id: Some(user_id),
            name: "開発"
        })
        .await?;
        let review = create!(Tag {
            user_id: Some(user_id),
            name: "確認"
        })
        .await?;
        let tags = [
            &planning,
            &review,
            &planning,
            &review,
            &planning,
            &development,
            &development,
            &development,
        ];

        for ((title, description, status, priority, due_on), tag) in examples.into_iter().zip(tags) {
            let task = create!(Task {
                user_id: Some(user_id),
                title,
                description: Some(description.to_owned()),
                status,
                priority,
                due_on,
            })
            .await?;

            task.tags().attach(tag).await?;
        }

        Ok(())
    })
    .await
}
