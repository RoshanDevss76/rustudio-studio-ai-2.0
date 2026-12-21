//! Identidad pública y enlaces oficiales de RUSTUDIO STUDIO AI 2.0.
//!
//! Este módulo contiene únicamente metadatos verificables del proyecto. Los roles
//! son atribuciones internas de Rustudio; no representan una verificación de
//! propiedad o autorización por parte de Roblox.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TeamMember {
    pub display_name: &'static str,
    pub roblox_username: &'static str,
    pub roblox_user_id: u64,
    pub roles: &'static [&'static str],
}

impl TeamMember {
    pub const fn profile_url(self) -> &'static str {
        match self.roblox_user_id {
            4_848_254_000 => "https://www.roblox.com/users/4848254000/profile",
            10_766_699_430 => "https://www.roblox.com/users/10766699430/profile",
            _ => "https://www.roblox.com/users/profile",
        }
    }

    pub const fn avatar_thumbnail_url(self) -> &'static str {
        match self.roblox_user_id {
            4_848_254_000 => "https://thumbnails.roblox.com/v1/users/avatar-headshot?userIds=4848254000&size=150x150&format=Png&isCircular=false",
            10_766_699_430 => "https://thumbnails.roblox.com/v1/users/avatar-headshot?userIds=10766699430&size=150x150&format=Png&isCircular=false",
            _ => "",
        }
    }
}

pub const APP_NAME: &str = "RUSTUDIO STUDIO AI 2.0";
pub const DISCORD_INVITE: &str = "https://discord.gg/FG4CPX653T";
pub const ROBLOX_USERS_LOOKUP_SOURCE: &str = "https://users.roblox.com/v1/usernames/users";
pub const ROBLOX_THUMBNAILS_SOURCE: &str = "https://thumbnails.roblox.com/v1/users/avatar-headshot";

pub const TEAM: &[TeamMember] = &[
    TeamMember {
        display_name: "ROSHAN_DEV",
        roblox_username: "Theander324",
        roblox_user_id: 4_848_254_000,
        roles: &["Founder", "Owner", "Lead Developer"],
    },
    TeamMember {
        display_name: "LUNA",
        roblox_username: "kya23712",
        roblox_user_id: 10_766_699_430,
        roles: &["Co-Owner", "Administrator", "Moderator"],
    },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IdentityText {
    pub identity: &'static str,
    pub identity_subtitle: &'static str,
    pub community: &'static str,
    pub community_subtitle: &'static str,
    pub open_discord: &'static str,
    pub credits: &'static str,
    pub profile: &'static str,
    pub avatar: &'static str,
    pub internal_roles: &'static str,
}

pub fn identity_text(language: &str) -> IdentityText {
    match language {
        "en" => IdentityText {
            identity: "Project identity",
            identity_subtitle: "Official links and team",
            community: "Community",
            community_subtitle: "Join the official Rustudio Discord.",
            open_discord: "Open official Discord",
            credits: "Team credits",
            profile: "Roblox profile",
            avatar: "Official avatar thumbnail",
            internal_roles: "Roles are internal Rustudio assignments.",
        },
        "pt" => IdentityText {
            identity: "Identidade do projeto",
            identity_subtitle: "Links oficiais e equipe",
            community: "Comunidade",
            community_subtitle: "Entre no Discord oficial do Rustudio.",
            open_discord: "Abrir Discord oficial",
            credits: "Créditos da equipe",
            profile: "Perfil Roblox",
            avatar: "Miniatura oficial do avatar",
            internal_roles: "Os cargos são atribuições internas do Rustudio.",
        },
        "fr" => IdentityText {
            identity: "Identité du projet",
            identity_subtitle: "Liens officiels et équipe",
            community: "Communauté",
            community_subtitle: "Rejoignez le Discord officiel de Rustudio.",
            open_discord: "Ouvrir le Discord officiel",
            credits: "Crédits de l'équipe",
            profile: "Profil Roblox",
            avatar: "Miniature officielle de l'avatar",
            internal_roles: "Les rôles sont des attributions internes à Rustudio.",
        },
        "de" => IdentityText {
            identity: "Projektidentität",
            identity_subtitle: "Offizielle Links und Team",
            community: "Community",
            community_subtitle: "Tritt dem offiziellen Rustudio-Discord bei.",
            open_discord: "Offiziellen Discord öffnen",
            credits: "Team-Credits",
            profile: "Roblox-Profil",
            avatar: "Offizielles Avatar-Miniaturbild",
            internal_roles: "Die Rollen sind interne Rustudio-Zuweisungen.",
        },
        "it" => IdentityText {
            identity: "Identità del progetto",
            identity_subtitle: "Link ufficiali e team",
            community: "Community",
            community_subtitle: "Unisciti al Discord ufficiale di Rustudio.",
            open_discord: "Apri il Discord ufficiale",
            credits: "Crediti del team",
            profile: "Profilo Roblox",
            avatar: "Miniatura ufficiale dell'avatar",
            internal_roles: "I ruoli sono assegnazioni interne a Rustudio.",
        },
        "ja" => IdentityText {
            identity: "プロジェクト情報",
            identity_subtitle: "公式リンクとチーム",
            community: "コミュニティ",
            community_subtitle: "Rustudio公式Discordに参加してください。",
            open_discord: "公式Discordを開く",
            credits: "チームクレジット",
            profile: "Robloxプロフィール",
            avatar: "公式アバターサムネイル",
            internal_roles: "役割はRustudio内部での割り当てです。",
        },
        "ko" => IdentityText {
            identity: "프로젝트 정보",
            identity_subtitle: "공식 링크 및 팀",
            community: "커뮤니티",
            community_subtitle: "Rustudio 공식 Discord에 참여하세요.",
            open_discord: "공식 Discord 열기",
            credits: "팀 크레딧",
            profile: "Roblox 프로필",
            avatar: "공식 아바타 썸네일",
            internal_roles: "역할은 Rustudio 내부 지정입니다.",
        },
        "zh-CN" => IdentityText {
            identity: "项目身份",
            identity_subtitle: "官方链接与团队",
            community: "社区",
            community_subtitle: "加入 Rustudio 官方 Discord。",
            open_discord: "打开官方 Discord",
            credits: "团队鸣谢",
            profile: "Roblox 个人资料",
            avatar: "官方头像缩略图",
            internal_roles: "这些角色是 Rustudio 内部设定。",
        },
        "ru" => IdentityText {
            identity: "Сведения о проекте",
            identity_subtitle: "Официальные ссылки и команда",
            community: "Сообщество",
            community_subtitle: "Присоединяйтесь к официальному Discord Rustudio.",
            open_discord: "Открыть официальный Discord",
            credits: "Участники команды",
            profile: "Профиль Roblox",
            avatar: "Официальная миниатюра аватара",
            internal_roles: "Роли назначены внутри Rustudio.",
        },
        _ => IdentityText {
            identity: "Identidad del proyecto",
            identity_subtitle: "Enlaces oficiales y equipo",
            community: "Comunidad",
            community_subtitle: "Únete al Discord oficial de Rustudio.",
            open_discord: "Abrir Discord oficial",
            credits: "Créditos del equipo",
            profile: "Perfil Roblox",
            avatar: "Miniatura oficial del avatar",
            internal_roles: "Los roles son atribuciones internas de Rustudio.",
        },
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
}

pub const LANGUAGES: &[Language] = &[
    Language {
        code: "es",
        name: "Español",
    },
    Language {
        code: "en",
        name: "English",
    },
    Language {
        code: "pt",
        name: "Português",
    },
    Language {
        code: "fr",
        name: "Français",
    },
    Language {
        code: "de",
        name: "Deutsch",
    },
    Language {
        code: "it",
        name: "Italiano",
    },
    Language {
        code: "ja",
        name: "日本語",
    },
    Language {
        code: "ko",
        name: "한국어",
    },
    Language {
        code: "zh-CN",
        name: "简体中文",
    },
    Language {
        code: "ru",
        name: "Русский",
    },
];

pub fn member_by_username(username: &str) -> Option<&'static TeamMember> {
    TEAM.iter()
        .find(|member| member.roblox_username.eq_ignore_ascii_case(username))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn team_links_use_numeric_roblox_ids() {
        assert_eq!(TEAM[0].roblox_user_id, 4_848_254_000);
        assert_eq!(TEAM[1].roblox_user_id, 10_766_699_430);
        assert!(TEAM
            .iter()
            .all(|member| member.profile_url().contains("/users/")
                && member.profile_url().contains("/profile")));
        assert!(TEAM
            .iter()
            .all(|member| !member.profile_url().contains("USUARIO")));
    }

    #[test]
    fn official_community_link_is_not_a_placeholder() {
        assert_eq!(DISCORD_INVITE, "https://discord.gg/FG4CPX653T");
        assert!(DISCORD_INVITE.starts_with("https://discord.gg/"));
    }

    #[test]
    fn supported_languages_are_unique_and_complete() {
        assert_eq!(LANGUAGES.len(), 10);
        let mut codes = std::collections::HashSet::new();
        assert!(LANGUAGES.iter().all(|language| codes.insert(language.code)));
        assert!(LANGUAGES.iter().any(|language| language.code == "es"));
        assert!(LANGUAGES.iter().any(|language| language.code == "zh-CN"));
    }

    #[test]
    fn identity_copy_exists_for_every_supported_language() {
        for language in LANGUAGES {
            let copy = identity_text(language.code);
            assert!(!copy.identity.is_empty());
            assert!(!copy.community.is_empty());
            assert!(!copy.credits.is_empty());
            assert!(!copy.open_discord.is_empty());
        }
        assert_eq!(identity_text("unknown").identity, "Identidad del proyecto");
    }
}
