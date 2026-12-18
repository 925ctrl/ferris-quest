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
            pub const ALL: &'static [$name] = &[]; // Your code here

            /// The word that names this command.
            pub fn word(self) -> &'static str {
                // Your code here
                todo!("the word for {self:?}")
            }

            /// The command named `text`, ignoring case and surrounding spaces.
            pub fn parse(text: &str) -> Option<$name> {
                // Your code here
                todo!("the command named {text:?}")
            }
        }
    };
}
