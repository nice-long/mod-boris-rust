//! Boris native mod: awk 30 mạng cho kiếm UE (bản nháp, CHƯA compile).

use mod_api::{self, Hand, Hooks, ItemPlace, LivingDeathPostEvent, ServerHost};

#[derive(Default)]
struct Mod;

/// Số mạng để awk (Bedrock: 30).
const AWAKEN_AT: i32 = 30;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn living_death_post(&self, host: &mut dyn ServerHost, event: &mut LivingDeathPostEvent<'_>) {
        let Some(uuid) = event.credited_player else {
            return;
        };
        let hand = ItemPlace::PlayerHand {
            player: uuid,
            hand: Hand::Main,
        };

        // UNVERIFIED: item_id() là tên tạm.
        let is_ue_sword = hand
            .with_stack(host, |stack| stack.item_id() == "ue:ue_sword")
            .unwrap_or(false);
        if !is_ue_sword {
            return;
        }

        // UNVERIFIED: đọc/ghi custom_data và kiểu trả về của exchange/transaction.
        let _ = host.transaction(|host, tx| {
            let current = hand.with_stack(host, |stack| kill_count(&stack)).unwrap_or(0);
            let next = (current + 1).min(AWAKEN_AT);
            let updated = hand.with_stack(host, |stack| set_kill_count(stack, next));
            if let Some(Ok(new_stack)) = updated {
                let _ = hand.exchange(host, tx, &new_stack, 1);
            }
            Ok::<(), ()>(())
        });
    }
}

/// UNVERIFIED: đọc số mạng từ custom_data.
fn kill_count(_stack: &mod_api::ItemStackView<'_>) -> i32 {
    0
}

/// UNVERIFIED: ghi số mạng vào custom_data.
fn set_kill_count(_stack: mod_api::ItemStackView<'_>, _count: i32) -> Result<mod_api::ItemStack, ()> {
    Err(())
}
