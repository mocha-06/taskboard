import { Form } from '@inertiajs/react';

export const labels = { google: 'Google', github: 'GitHub' };
export type Provider = keyof typeof labels;

export function LinkNotice({ provider }: { provider: Provider }) {
    return (
        <section className="tb-auth-notice tb-link-notice" role="alert">
            <strong>{labels[provider]}でログインできませんでした</strong>
            <p>同じメールアドレスで登録済みの方は、次の手順で連携してください。</p>
            <ol>
                <li>登録時の方法でログインします。</li>
                <li>ボードの「アカウント設定」で「{labels[provider]}と連携」を選びます。</li>
            </ol>
        </section>
    );
}

export function SocialAccounts({ providers }: { providers: Provider[] }) {
    if (!providers.length) return null;
    return (
        <section className="tb-social" aria-label="外部アカウントでログイン">
            {providers.map((provider) => (
                <Form key={provider} action={`/auth/${provider}/redirect`} method="post">
                    {({ processing }) => (
                        <button className="tb-secondary" type="submit" disabled={processing}>
                            {labels[provider]}で続ける
                        </button>
                    )}
                </Form>
            ))}
            <small>初回はアカウントを作成します。登録済みの方はログイン後に「アカウント設定」から連携できます。</small>
        </section>
    );
}
