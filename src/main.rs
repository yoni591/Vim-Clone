use  ncurses::*;

fn main() {
    initscr();
    addstr("hiworld").unwrap();
    refresh();
    getch();

    endwin();
    return 0;
}
