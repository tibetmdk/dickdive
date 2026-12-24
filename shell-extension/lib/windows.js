import Meta from 'gi://Meta';

/** Frame of the application's most recently used window on this workspace. */
export function findWindow(wmClass) {
    const workspace = global.workspace_manager.get_active_workspace();
    const frame = global.display
        .get_tab_list(Meta.TabList.NORMAL, workspace)
        .filter(window => window.get_wm_class()?.toLowerCase() === wmClass && !window.minimized)
        .map(window => window.get_frame_rect())
        .find(({width}) => width > 0);
    if (!frame)
        throw new Error(`No visible window of ${wmClass}`);
    return frame;
}
