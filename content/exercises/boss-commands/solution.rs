/// Generates a command enum with `ALL`, `word` and `parse`.
#[macro_export]
macro_rules! commands {
    (enum $name:ident { $($variant:ident = $word:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            /// Every command, in declaration order.
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            /// The word that names this command.
            pub fn word(self) -> &'static str {
                match self {
                    $($name::$variant => $word),+
                }
            }

            /// The command named `text`, ignoring case and surrounding spaces.
            pub fn parse(text: &str) -> Option<$name> {
                let text = text.trim();
                $(
                    if text.eq_ignore_ascii_case($word) {
                        return Some($name::$variant);
                    }
                )+
                None
            }
        }
    };
}
