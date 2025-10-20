const jwt = require('jsonwebtoken');
const User = require('../models/User');

/**
 * Middleware để bảo vệ các route yêu cầu xác thực
 */
const protect = async (req, res, next) => {
  let token;

  // Kiểm tra token trong header Authorization
  if (
    req.headers.authorization &&
    req.headers.authorization.startsWith('Bearer')
  ) {
    try {
      // Lấy token từ header
      token = req.headers.authorization.split(' ')[1];

      // Giải mã token
      const decoded = jwt.verify(token, process.env.JWT_SECRET);

      // Lấy thông tin user từ token (không bao gồm password)
      req.user = await User.findById(decoded.id).select('-password');

      if (!req.user) {
        return res.status(401).json({
          success: false,
          message: 'Người dùng không tồn tại',
        });
      }

      next();
    } catch (error) {
      console.error('Token verification error:', error);
      return res.status(401).json({
        success: false,
        message: 'Token không hợp lệ hoặc đã hết hạn',
      });
    }
  } else {
    return res.status(401).json({
      success: false,
      message: 'Không có token xác thực',
    });
  }
};

module.exports = { protect };