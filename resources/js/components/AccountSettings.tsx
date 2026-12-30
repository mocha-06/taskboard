import { Form } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { labels, type Provider } from './SocialAccounts';
import { TaskIcon } from './tasks/TaskIcon';

export type Account = {
    email: string | null;
    guest: boolean;
    providers: Provider[];
    linked: Provider[];
    canUnlink: boolean;
    deleteNonce: string | null;
};

type Screen = 'settings' | 'delete' | 'confirm' | Provider;

export function AccountSettings({ account }: { account: Account }) {
    const [screen, setScreen] = useState<Screen | null>(account.deleteNonce ? 'confirm' : null);
    const dialog = useRef<HTMLDialogElement>(null);
    const title = useRef<HTMLHeadingElement>(null);
    const close = () => setScreen(null);
    const back = () => setScreen('settings');

    useEffect(() => {
        if (screen) {
            dialog.current?.showModal();
            title.current?.focus();
        } else {
            dialog.current?.close();
        }
    }, [screen]);

    if (account.guest) return null;
    const deleting = screen === 'delete' || screen === 'confirm';
    const unlink = screen === 'google' || screen === 'github' ? screen : null;
    return (
        <>
            <button type="button" className="tb-secondary" onClick={back}>
                アカウント設定
            </button>
            <dialog
                className="tb-dialog tb-account-dialog"
                ref={dialog}
                aria-labelledby="account-title"
                onCancel={close}
            >
                <header className="tb-dialog-heading">
                    <h2 id="account-title" tabIndex={-1} ref={title}>
                        {deleting
                            ? 'アカウントを削除しますか？'
                            : unlink
                              ? `${labels[unlink]}の連携を解除しますか？`
                              : 'アカウント設定'}
                    </h2>
                    <button className="tb-icon-button" type="button" aria-label="閉じる" onClick={close}>
                        <TaskIcon name="close" />
                    </button>
                </header>
                <div className="tb-account-email">{account.email}</div>
                {screen === 'settings' && (
                    <>
                        <LoginMethods account={account} onUnlink={setScreen} />
                        <div className="tb-account-remove">
                            <button type="button" className="tb-delete" onClick={() => setScreen('delete')}>
                                アカウントを削除
                            </button>
                        </div>
                    </>
                )}
                {unlink && (
                    <Form action={`/auth/${unlink}/link`} method="delete" onSuccess={close} disableWhileProcessing>
                        {labels[unlink]}ではログインできなくなります。タスクとタグはそのまま残ります。
                        <footer className="tb-dialog-footer">
                            <button type="button" className="tb-secondary" onClick={back}>
                                キャンセル
                            </button>
                            <button type="submit" className="tb-danger">
                                連携を解除する
                            </button>
                        </footer>
                    </Form>
                )}
                {deleting && (
                    <DeleteAccount
                        account={account}
                        nonce={screen === 'confirm' ? account.deleteNonce : null}
                        back={back}
                    />
                )}
            </dialog>
        </>
    );
}

function LoginMethods({ account, onUnlink }: { account: Account; onUnlink: (provider: Provider) => void }) {
    if (!account.providers.length) return null;
    return (
        <section aria-label="ログイン方法" className="tb-account-methods">
            <h3>ログイン方法</h3>
            <div>同じメールアドレスのアカウントを連携できます。</div>
            {account.providers.map((provider) => (
                <div className="tb-method" key={provider}>
                    <strong>{labels[provider]}</strong>
                    {account.linked.includes(provider) ? (
                        <>
                            <span>連携済み</span>
                            {account.canUnlink && (
                                <button
                                    type="button"
                                    className="tb-secondary"
                                    aria-label={`${labels[provider]}の連携を解除`}
                                    onClick={() => onUnlink(provider)}
                                >
                                    解除
                                </button>
                            )}
                        </>
                    ) : (
                        <Form action={`/auth/${provider}/link`} method="post" disableWhileProcessing>
                            <button className="tb-secondary" type="submit">
                                {labels[provider]}と連携
                            </button>
                        </Form>
                    )}
                </div>
            ))}
            {account.linked.length === 1 && <div>最後の連携は解除できません。先に別のサービスと連携してください。</div>}
        </section>
    );
}

function DeleteAccount({ account, nonce, back }: { account: Account; nonce: string | null; back: () => void }) {
    const [confirmation, setConfirmation] = useState('');
    const [passwordMode, setPasswordMode] = useState(!account.linked.length);
    return (
        <>
            <div className="tb-account-warning">
                <strong>削除すると元に戻せません。</strong>
                タスク、タグ、外部連携をすべて削除し、すべての端末からログアウトします。Google・GitHubのアカウントは残ります。
            </div>
            {!nonce && !passwordMode ? (
                <div className="tb-fields">
                    <strong>連携済みのサービスで本人確認</strong>
                    <div>認証後に最終確認があります。</div>
                    {account.linked.map((provider) => (
                        <Form
                            key={provider}
                            method="post"
                            action={`/account/verify/${provider}`}
                            disableWhileProcessing
                        >
                            <button type="submit" className="tb-secondary">
                                {labels[provider]}で本人確認
                            </button>
                        </Form>
                    ))}
                    <button type="button" className="tb-auth-switch" onClick={() => setPasswordMode(true)}>
                        登録時のパスワードを使う
                    </button>
                    <button type="button" className="tb-secondary" onClick={back}>
                        キャンセル
                    </button>
                </div>
            ) : (
                <Form action="/account" method="delete" disableWhileProcessing>
                    {({ errors, processing }) => (
                        <>
                            <div className="tb-fields">
                                {nonce ? (
                                    <>
                                        <input type="hidden" name="nonce" value={nonce} />
                                        <strong>本人確認が完了しました。5分以内に確定してください。</strong>
                                    </>
                                ) : (
                                    <label>
                                        現在のパスワード
                                        <input
                                            type="password"
                                            name="password"
                                            autoComplete="current-password"
                                            required
                                        />
                                    </label>
                                )}
                                <label>
                                    確認のため「削除」と入力してください
                                    <input
                                        name="confirmation"
                                        value={confirmation}
                                        autoComplete="off"
                                        onChange={(event) => setConfirmation(event.target.value)}
                                        required
                                    />
                                </label>
                                {Object.values(errors).map((error) => (
                                    <span role="alert" className="tb-error" key={error}>
                                        {error}
                                    </span>
                                ))}
                            </div>
                            <footer className="tb-dialog-footer">
                                <button type="button" className="tb-secondary" onClick={back}>
                                    キャンセル
                                </button>
                                <button
                                    type="submit"
                                    className="tb-danger"
                                    disabled={processing || confirmation !== '削除' || !!errors.nonce}
                                >
                                    完全に削除する
                                </button>
                            </footer>
                        </>
                    )}
                </Form>
            )}
        </>
    );
}
