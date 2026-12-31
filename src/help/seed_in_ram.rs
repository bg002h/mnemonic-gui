//! The help text of the one-click wallet: how to keep the seed file in an
//! encrypted folder in RAM (design/SPEC_gui_one_click_wallet.md §9).

/// A paragraph, or a block of commands.
pub enum Part {
    Text(&'static str),
    Commands(&'static str),
}

pub const PARTS: &[Part] = &[
    Part::Text("Keep your seed file in memory only (Linux)"),
    Part::Text("These steps make a small encrypted folder that exists only in memory. Its key is random and never shown or saved, so nobody can open the folder again once it is closed or the power is off. Keep your seed on paper or steel too. You need administrator rights and the cryptsetup program."),
    Part::Text("1. Make the folder."),
    Part::Commands(r#"sudo mkdir -p -m 700 /run/seedbox /run/seedbox/ram
sudo mount -t tmpfs -o size=64m,mode=0700 tmpfs /run/seedbox/ram
sudo truncate -s 48M /run/seedbox/ram/box
sudo cryptsetup open --type plain --cipher aes-xts-plain64 --key-size 512 --key-file /dev/urandom /run/seedbox/ram/box seedbox
sudo mkfs.ext4 -q /dev/mapper/seedbox
sudo mkdir -p /run/seed
sudo mount -o nosuid,nodev,noexec /dev/mapper/seedbox /run/seed
sudo chown "$USER": /run/seed
sudo chmod 700 /run/seed"#),
    Part::Text("2. Check it. The source should read /dev/mapper/seedbox. If nothing shows, stop and do not write the seed."),
    Part::Commands("findmnt /run/seed"),
    Part::Text("3. Write the seed file. First switch swap off, so that the words cannot reach the disk from the memory of the terminal. Swap comes back at the next start."),
    Part::Commands("sudo swapoff -a"),
    Part::Text("If it reports an error, close other programs and run it again before you type the words. Then run this and type the words twice, each time on one line with Enter at the end. They do not show while you type, and they do not go into your shell's history."),
    Part::Commands(r#"sh -c 'umask 077; trap "stty echo" EXIT; trap "exit 1" INT; stty -echo
echo "Type the words on one line:"; read -r a
echo "Type them again:"; read -r b
if [ -z "$a" ] || [ "$a" != "$b" ]; then echo "The two lines are empty or differ. Nothing was written."
else printf "%s\n" "$a" > /run/seed/seed.txt && echo "Written."; fi'"#),
    Part::Text("The button finds most mistakes in the words, but not every one. If you know the fingerprint or the first address of this wallet, compare it with the result."),
    Part::Text("4. Press \"Make the wallet\". Save anything that holds the seed, such as the ms1 seed card, only in /run/seed. The wallet files hold no seed, so they can go to a folder that lasts."),
    Part::Text("5. Press \"Clear result\". If you copied the ms1 seed card, copy something else and delete the card from your clipboard history if you have one. Then close the folder. Everything in it is gone for good. If a command says the folder is busy, close the programs that use it and run all three again."),
    Part::Commands(r#"sudo umount /run/seed
sudo cryptsetup close seedbox
sudo umount /run/seedbox/ram"#),
    Part::Text("Do not hibernate while the folder is open. Hibernation copies memory to the disk, with the seed and the key in it. Some laptops do that by themselves after a while with the lid closed. Ordinary sleep keeps everything in memory."),
];
