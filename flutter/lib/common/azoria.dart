import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:get/get.dart';
import 'package:window_manager/window_manager.dart';

// Read by `technician_name()` in src/azoria.rs.
const _kOptionTechnicianName = 'azoria-technician-name';

/// Must match `display_name()` in src/azoria.rs: the app finds its window by this title.
String get appDisplayName {
  final name = bind.mainGetBuildinOption(key: 'azoria-display-name');
  return name.isEmpty ? bind.mainGetAppNameSync() : name;
}

bool get isAzoriaTechnician => bind.isCustomClient() && bind.isOutgoingOnly();
bool get isAzoriaSupport => bind.isCustomClient() && bind.isIncomingOnly();

const kAzoriaWebsite = 'https://www.azoria.com.au';
const kAzoriaPrivacyPolicy = 'https://www.azoria.com.au/privacy-policy';
const kAgplLicence = 'https://www.gnu.org/licenses/agpl-3.0.html';

/// Asks the customer before an action that would end the session.
/// Returns whether to go ahead.
Future<bool> confirmEndSupportSession({required bool connected}) async {
  if (!isAzoriaSupport || !connected) return true;
  // The window may be closed from the taskbar while it is minimised.
  if (await windowManager.isMinimized()) await windowManager.restore();
  await windowManager.show();
  final end = await gFFI.dialogManager.show<bool>((setState, close, context) {
    return CustomAlertDialog(
      title: const Text('End the support session?'),
      content: const Text('Your Azoria technician will be disconnected.'),
      actions: [
        dialogButton('Keep going',
            onPressed: () => close(false), isOutline: true),
        dialogButton('End session', onPressed: () => close(true)),
      ],
      onSubmit: () => close(true),
      onCancel: () => close(false),
    );
  }, tag: 'azoria-end-session');
  return end ?? false;
}

final _technicianName =
    bind.mainGetLocalOption(key: _kOptionTechnicianName).trim().obs;

/// Asks for the name customers see if it is not set yet.
/// Returns false if the technician cancels.
Future<bool> ensureTechnicianName() async {
  if (!isAzoriaTechnician || _technicianName.value.isNotEmpty) return true;
  return await _editTechnicianName();
}

Future<bool> _editTechnicianName() async {
  final controller = TextEditingController(text: _technicianName.value);
  String? error;
  final saved = await gFFI.dialogManager.show<bool>((setState, close, context) {
    submit() async {
      final name = controller.text.trim();
      if (name.isEmpty) {
        setState(() => error = 'Enter your name');
        return;
      }
      await bind.mainSetLocalOption(key: _kOptionTechnicianName, value: name);
      _technicianName.value = name;
      close(true);
    }

    return CustomAlertDialog(
      title: const Text('Your preferred name'),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const Text('Customers see this name when you connect to them.'),
          const SizedBox(height: 12),
          TextField(
            controller: controller,
            autofocus: true,
            maxLength: 40,
            decoration: InputDecoration(labelText: 'Name', errorText: error),
          ),
        ],
      ),
      actions: [
        dialogButton('Cancel', onPressed: () => close(false), isOutline: true),
        dialogButton('OK', onPressed: submit),
      ],
      onSubmit: submit,
      onCancel: () => close(false),
    );
  }, tag: _kOptionTechnicianName);
  return saved ?? false;
}

class TechnicianNameBoard extends StatefulWidget {
  const TechnicianNameBoard({Key? key}) : super(key: key);

  @override
  State<TechnicianNameBoard> createState() => _TechnicianNameBoardState();
}

class _TechnicianNameBoardState extends State<TechnicianNameBoard> {
  Timer? _askTimer;

  @override
  void initState() {
    super.initState();
    // The dialog overlay is not attached until the first frames are drawn.
    _askTimer = Timer(const Duration(seconds: 1), ensureTechnicianName);
  }

  @override
  void dispose() {
    _askTimer?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final textColor = Theme.of(context).textTheme.titleLarge?.color;
    return Container(
      margin: const EdgeInsets.only(left: 20, right: 16, top: 13, bottom: 13),
      padding: const EdgeInsets.only(left: 7),
      decoration: const BoxDecoration(
          border: Border(left: BorderSide(width: 2, color: MyTheme.accent))),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text('Your name',
              style:
                  TextStyle(fontSize: 14, color: textColor?.withOpacity(0.5))),
          const SizedBox(height: 6),
          Row(
            children: [
              Expanded(
                child: Obx(() => Text(
                      _technicianName.value.isEmpty
                          ? 'Not set'
                          : _technicianName.value,
                      overflow: TextOverflow.ellipsis,
                      style: const TextStyle(fontSize: 15),
                    )),
              ),
              Tooltip(
                message: 'Change name',
                child: InkWell(
                  onTap: _editTechnicianName,
                  child: Icon(Icons.edit,
                      size: 20, color: textColor?.withOpacity(0.5)),
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Text('Customers see this when you connect.',
              style: Theme.of(context).textTheme.bodySmall),
        ],
      ),
    );
  }
}
