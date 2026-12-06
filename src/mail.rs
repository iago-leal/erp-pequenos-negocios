use laravel::mail::Mailable;

#[derive(Debug, Clone, Mailable)]
#[mail(subject = "Redefinição de senha")]
pub struct ResetPasswordLink {
    pub name: String,
    pub url: String,
    pub minutes: u64,
}
