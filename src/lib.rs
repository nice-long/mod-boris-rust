//! Boris native mod: awk 30 mạng cho kiếm UE (bản nháp, CHƯA compile).
//! Các chỗ đánh dấu UNVERIFIED là chữ ký chưa thấy trong API, cần sửa khi build báo lỗi.

use mod_api::{self, Hand, Hooks, ItemPlace, LivingDeathPostEvent, ServerHost};

#[derive(Default)]
struct Mod;

/// Số mạng để awk (Bedrock: 30).
const AWAKEN_AT: i32 = 30;

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    /// Người chơi được ghi công cho một kill: nếu đang cầm ue_sword, cộng 1 mạng.
    fn living_death_post(&self, host: &mut dyn ServerHost, event: &mut LivingDeathPostEvent<'_>) {
        // Chỉ tính kill của người chơi (credited_player là UUID).
        let Some(uuid) = event.credited_player else {
            return;
        };
        let hand = ItemPlace::PlayerHand {
            player: uuid,
            hand: Hand::Main,
        };

        // UNVERIFIED: kiểm tra id vật phẩm trong tay là ue:ue_sword.
        // Có thể cần đổi `item_id()` thành hàm thật trong ItemStackView.
        let is_ue_sword = hand
            .with_stack(host, |stack| stack.item_id() == "ue:ue_sword")
            .unwrap_or(false);
        if !is_ue_sword {
            return;
        }

        // Đọc số mạng hiện tại và ghi lại. Ghi trong transaction để hoàn tác nếu lỗi.
        // UNVERIFIED: đọc/ghi custom_data (Compound) và kiểu trả về của exchange/transaction.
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

/// UNVERIFIED: đọc số mạng từ custom_data của vật phẩm.
fn kill_count(_stack: &mod_api::ItemStackView<'_>) -> i32 {
    0
}

/// UNVERIFIED: ghi số mạng vào custom_data, trả về ItemStack mới.
fn set_kill_count(_stack: mod_api::ItemStackView<'_>, _count: i32) -> Result<mod_api::ItemStack, ()> {
    Err(())
}
