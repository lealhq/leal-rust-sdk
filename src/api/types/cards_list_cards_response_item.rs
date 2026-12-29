pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListCardsResponseItem {
    /// Apple Wallet layout: 'store_card' (the classic layout) or 'poster' (iOS 27 full-bleed artwork; iPhones on iOS 26 or earlier show the store card)
    #[serde(default)]
    pub apple_pass_style: String,
    /// ISO 8601 timestamp when the card was archived, or null if active
    #[serde(default)]
    pub archived_at: String,
    /// Up to two extra front-of-pass fields
    #[serde(default)]
    pub auxiliary_fields: Vec<String>,
    /// Hex colour for the card background (e.g. '#6B4226')
    #[serde(default)]
    pub card_color: String,
    /// ISO 8601 creation timestamp
    #[serde(default)]
    pub created_at: String,
    /// Number of customer card instances issued
    #[serde(default)]
    pub customer_cards_count: i64,
    /// ISO 8601 timestamp when the card expires, or null if it does not expire
    #[serde(default)]
    pub expires_at: String,
    /// Up to two buttons: Featured Actions under the iOS 27 poster, and links under the pass in Google Wallet
    #[serde(default)]
    pub featured_actions: Vec<String>,
    /// How the logo sits on Google Wallet: 'round' (the square icon in a circle, with the store name) or 'wide' (the logo in place of the circle and store name)
    #[serde(default)]
    pub google_logo_style: String,
    #[serde(default)]
    pub google_wallet: ListCardsResponseItemGoogleWallet,
    /// Optional header text displayed on the card
    #[serde(default)]
    pub header_text: String,
    /// Unique card ID
    #[serde(default)]
    pub id: i64,
    /// Number of stamps pre-filled on new customer cards (0 to stamps_required - 1)
    #[serde(default)]
    pub initial_stamps: i64,
    /// Card name (e.g. 'Coffee Loyalty Card')
    #[serde(default)]
    pub name: String,
    /// Language of the wording Leal puts on wallet passes ('Stamps', 'Next reward' and so on): 'en', 'de', 'es', 'fr', 'it', 'ja' or 'pt'. Null means English. Text you supply (header, fields, rewards) is never translated
    #[serde(default)]
    pub pass_language: String,
    /// What the wallet pass QR holds: 'link' (the customer's invite link with the card code after the #, readable by the Leal scanner and by `search`) or 'code' (the bare card code). Cards created before referrals use 'code'
    #[serde(default)]
    pub qr_style: String,
    /// Stamps the invited friend gets when the referral pays out
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub referee_stamps: f64,
    /// Whether customers can invite friends from the back of their pass. A referral pays out when the store first stamps the friend's card for a visit (a scan, or the API/POS), never for signing up
    #[serde(default)]
    pub referrals_enabled: bool,
    /// Stamps the inviting customer gets when the referral pays out
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub referrer_stamps: f64,
    /// Number of rewards defined for this card
    #[serde(default)]
    pub rewards_count: i64,
    /// Whether wallet passes show the member name field
    #[serde(default)]
    pub show_member_field: bool,
    /// Whether wallet passes show the stamps-to-reward field
    #[serde(default)]
    pub show_stamps_to_reward_field: bool,
    /// Hex colour for stamp backgrounds
    #[serde(default)]
    pub stamp_background_color: String,
    /// Hex colour for stamp icons
    #[serde(default)]
    pub stamp_color: String,
    /// Icon used for stamps (e.g. 'coffee', 'heart', 'star')
    #[serde(default)]
    pub stamp_icon: String,
    /// Number of stamps needed to complete the card (1–21)
    #[serde(default)]
    pub stamps_required: i64,
    /// Hex colour for the strip (when strip_type is 'color')
    #[serde(default)]
    pub strip_color: String,
    /// Opacity (0–100) of the strip background over the card colour, for a colour, an uploaded image or a preset alike. 100 renders the colour or image exactly as supplied; lower values let the card colour show through
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub strip_opacity: f64,
    /// Preset strip image identifier (when strip_type is 'preset')
    #[serde(default)]
    pub strip_preset: String,
    /// Strip image type: 'color', 'image', or 'preset'
    #[serde(default)]
    pub strip_type: String,
    /// Hex colour for card text
    #[serde(default)]
    pub text_color: String,
    /// ISO 8601 last-update timestamp
    #[serde(default)]
    pub updated_at: String,
}

impl ListCardsResponseItem {
    pub fn builder() -> ListCardsResponseItemBuilder {
        <ListCardsResponseItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListCardsResponseItemBuilder {
    apple_pass_style: Option<String>,
    archived_at: Option<String>,
    auxiliary_fields: Option<Vec<String>>,
    card_color: Option<String>,
    created_at: Option<String>,
    customer_cards_count: Option<i64>,
    expires_at: Option<String>,
    featured_actions: Option<Vec<String>>,
    google_logo_style: Option<String>,
    google_wallet: Option<ListCardsResponseItemGoogleWallet>,
    header_text: Option<String>,
    id: Option<i64>,
    initial_stamps: Option<i64>,
    name: Option<String>,
    pass_language: Option<String>,
    qr_style: Option<String>,
    referee_stamps: Option<f64>,
    referrals_enabled: Option<bool>,
    referrer_stamps: Option<f64>,
    rewards_count: Option<i64>,
    show_member_field: Option<bool>,
    show_stamps_to_reward_field: Option<bool>,
    stamp_background_color: Option<String>,
    stamp_color: Option<String>,
    stamp_icon: Option<String>,
    stamps_required: Option<i64>,
    strip_color: Option<String>,
    strip_opacity: Option<f64>,
    strip_preset: Option<String>,
    strip_type: Option<String>,
    text_color: Option<String>,
    updated_at: Option<String>,
}

impl ListCardsResponseItemBuilder {
    pub fn apple_pass_style(mut self, value: impl Into<String>) -> Self {
        self.apple_pass_style = Some(value.into());
        self
    }

    pub fn archived_at(mut self, value: impl Into<String>) -> Self {
        self.archived_at = Some(value.into());
        self
    }

    pub fn auxiliary_fields(mut self, value: Vec<String>) -> Self {
        self.auxiliary_fields = Some(value);
        self
    }

    pub fn card_color(mut self, value: impl Into<String>) -> Self {
        self.card_color = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn customer_cards_count(mut self, value: i64) -> Self {
        self.customer_cards_count = Some(value);
        self
    }

    pub fn expires_at(mut self, value: impl Into<String>) -> Self {
        self.expires_at = Some(value.into());
        self
    }

    pub fn featured_actions(mut self, value: Vec<String>) -> Self {
        self.featured_actions = Some(value);
        self
    }

    pub fn google_logo_style(mut self, value: impl Into<String>) -> Self {
        self.google_logo_style = Some(value.into());
        self
    }

    pub fn google_wallet(mut self, value: ListCardsResponseItemGoogleWallet) -> Self {
        self.google_wallet = Some(value);
        self
    }

    pub fn header_text(mut self, value: impl Into<String>) -> Self {
        self.header_text = Some(value.into());
        self
    }

    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn initial_stamps(mut self, value: i64) -> Self {
        self.initial_stamps = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn pass_language(mut self, value: impl Into<String>) -> Self {
        self.pass_language = Some(value.into());
        self
    }

    pub fn qr_style(mut self, value: impl Into<String>) -> Self {
        self.qr_style = Some(value.into());
        self
    }

    pub fn referee_stamps(mut self, value: f64) -> Self {
        self.referee_stamps = Some(value);
        self
    }

    pub fn referrals_enabled(mut self, value: bool) -> Self {
        self.referrals_enabled = Some(value);
        self
    }

    pub fn referrer_stamps(mut self, value: f64) -> Self {
        self.referrer_stamps = Some(value);
        self
    }

    pub fn rewards_count(mut self, value: i64) -> Self {
        self.rewards_count = Some(value);
        self
    }

    pub fn show_member_field(mut self, value: bool) -> Self {
        self.show_member_field = Some(value);
        self
    }

    pub fn show_stamps_to_reward_field(mut self, value: bool) -> Self {
        self.show_stamps_to_reward_field = Some(value);
        self
    }

    pub fn stamp_background_color(mut self, value: impl Into<String>) -> Self {
        self.stamp_background_color = Some(value.into());
        self
    }

    pub fn stamp_color(mut self, value: impl Into<String>) -> Self {
        self.stamp_color = Some(value.into());
        self
    }

    pub fn stamp_icon(mut self, value: impl Into<String>) -> Self {
        self.stamp_icon = Some(value.into());
        self
    }

    pub fn stamps_required(mut self, value: i64) -> Self {
        self.stamps_required = Some(value);
        self
    }

    pub fn strip_color(mut self, value: impl Into<String>) -> Self {
        self.strip_color = Some(value.into());
        self
    }

    pub fn strip_opacity(mut self, value: f64) -> Self {
        self.strip_opacity = Some(value);
        self
    }

    pub fn strip_preset(mut self, value: impl Into<String>) -> Self {
        self.strip_preset = Some(value.into());
        self
    }

    pub fn strip_type(mut self, value: impl Into<String>) -> Self {
        self.strip_type = Some(value.into());
        self
    }

    pub fn text_color(mut self, value: impl Into<String>) -> Self {
        self.text_color = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListCardsResponseItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`apple_pass_style`](ListCardsResponseItemBuilder::apple_pass_style)
    /// - [`archived_at`](ListCardsResponseItemBuilder::archived_at)
    /// - [`auxiliary_fields`](ListCardsResponseItemBuilder::auxiliary_fields)
    /// - [`card_color`](ListCardsResponseItemBuilder::card_color)
    /// - [`created_at`](ListCardsResponseItemBuilder::created_at)
    /// - [`customer_cards_count`](ListCardsResponseItemBuilder::customer_cards_count)
    /// - [`expires_at`](ListCardsResponseItemBuilder::expires_at)
    /// - [`featured_actions`](ListCardsResponseItemBuilder::featured_actions)
    /// - [`google_logo_style`](ListCardsResponseItemBuilder::google_logo_style)
    /// - [`google_wallet`](ListCardsResponseItemBuilder::google_wallet)
    /// - [`header_text`](ListCardsResponseItemBuilder::header_text)
    /// - [`id`](ListCardsResponseItemBuilder::id)
    /// - [`initial_stamps`](ListCardsResponseItemBuilder::initial_stamps)
    /// - [`name`](ListCardsResponseItemBuilder::name)
    /// - [`pass_language`](ListCardsResponseItemBuilder::pass_language)
    /// - [`qr_style`](ListCardsResponseItemBuilder::qr_style)
    /// - [`referee_stamps`](ListCardsResponseItemBuilder::referee_stamps)
    /// - [`referrals_enabled`](ListCardsResponseItemBuilder::referrals_enabled)
    /// - [`referrer_stamps`](ListCardsResponseItemBuilder::referrer_stamps)
    /// - [`rewards_count`](ListCardsResponseItemBuilder::rewards_count)
    /// - [`show_member_field`](ListCardsResponseItemBuilder::show_member_field)
    /// - [`show_stamps_to_reward_field`](ListCardsResponseItemBuilder::show_stamps_to_reward_field)
    /// - [`stamp_background_color`](ListCardsResponseItemBuilder::stamp_background_color)
    /// - [`stamp_color`](ListCardsResponseItemBuilder::stamp_color)
    /// - [`stamp_icon`](ListCardsResponseItemBuilder::stamp_icon)
    /// - [`stamps_required`](ListCardsResponseItemBuilder::stamps_required)
    /// - [`strip_color`](ListCardsResponseItemBuilder::strip_color)
    /// - [`strip_opacity`](ListCardsResponseItemBuilder::strip_opacity)
    /// - [`strip_preset`](ListCardsResponseItemBuilder::strip_preset)
    /// - [`strip_type`](ListCardsResponseItemBuilder::strip_type)
    /// - [`text_color`](ListCardsResponseItemBuilder::text_color)
    /// - [`updated_at`](ListCardsResponseItemBuilder::updated_at)
    pub fn build(self) -> Result<ListCardsResponseItem, BuildError> {
        Ok(ListCardsResponseItem {
            apple_pass_style: self
                .apple_pass_style
                .ok_or_else(|| BuildError::missing_field("apple_pass_style"))?,
            archived_at: self
                .archived_at
                .ok_or_else(|| BuildError::missing_field("archived_at"))?,
            auxiliary_fields: self
                .auxiliary_fields
                .ok_or_else(|| BuildError::missing_field("auxiliary_fields"))?,
            card_color: self
                .card_color
                .ok_or_else(|| BuildError::missing_field("card_color"))?,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            customer_cards_count: self
                .customer_cards_count
                .ok_or_else(|| BuildError::missing_field("customer_cards_count"))?,
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            featured_actions: self
                .featured_actions
                .ok_or_else(|| BuildError::missing_field("featured_actions"))?,
            google_logo_style: self
                .google_logo_style
                .ok_or_else(|| BuildError::missing_field("google_logo_style"))?,
            google_wallet: self
                .google_wallet
                .ok_or_else(|| BuildError::missing_field("google_wallet"))?,
            header_text: self
                .header_text
                .ok_or_else(|| BuildError::missing_field("header_text"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            initial_stamps: self
                .initial_stamps
                .ok_or_else(|| BuildError::missing_field("initial_stamps"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            pass_language: self
                .pass_language
                .ok_or_else(|| BuildError::missing_field("pass_language"))?,
            qr_style: self
                .qr_style
                .ok_or_else(|| BuildError::missing_field("qr_style"))?,
            referee_stamps: self
                .referee_stamps
                .ok_or_else(|| BuildError::missing_field("referee_stamps"))?,
            referrals_enabled: self
                .referrals_enabled
                .ok_or_else(|| BuildError::missing_field("referrals_enabled"))?,
            referrer_stamps: self
                .referrer_stamps
                .ok_or_else(|| BuildError::missing_field("referrer_stamps"))?,
            rewards_count: self
                .rewards_count
                .ok_or_else(|| BuildError::missing_field("rewards_count"))?,
            show_member_field: self
                .show_member_field
                .ok_or_else(|| BuildError::missing_field("show_member_field"))?,
            show_stamps_to_reward_field: self
                .show_stamps_to_reward_field
                .ok_or_else(|| BuildError::missing_field("show_stamps_to_reward_field"))?,
            stamp_background_color: self
                .stamp_background_color
                .ok_or_else(|| BuildError::missing_field("stamp_background_color"))?,
            stamp_color: self
                .stamp_color
                .ok_or_else(|| BuildError::missing_field("stamp_color"))?,
            stamp_icon: self
                .stamp_icon
                .ok_or_else(|| BuildError::missing_field("stamp_icon"))?,
            stamps_required: self
                .stamps_required
                .ok_or_else(|| BuildError::missing_field("stamps_required"))?,
            strip_color: self
                .strip_color
                .ok_or_else(|| BuildError::missing_field("strip_color"))?,
            strip_opacity: self
                .strip_opacity
                .ok_or_else(|| BuildError::missing_field("strip_opacity"))?,
            strip_preset: self
                .strip_preset
                .ok_or_else(|| BuildError::missing_field("strip_preset"))?,
            strip_type: self
                .strip_type
                .ok_or_else(|| BuildError::missing_field("strip_type"))?,
            text_color: self
                .text_color
                .ok_or_else(|| BuildError::missing_field("text_color"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
